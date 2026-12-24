package main

import (
	"bufio"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"strings"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/exit"
	"github.com/TheArctesian/anima/link/tunnel"
)

func TestManagedExitPeer(t *testing.T) {
	hub := startHub(t)
	until := time.Now().Unix() + 600
	order := strings.Repeat("a", 32)
	peer := func(action, request string) (string, int) {
		return hub.ctl(t, "vpn.peer", fmt.Sprintf(`{"order":%q,"region":"sea","until":%d,"action":%q}`, request, until, action))
	}
	if _, code := peer("issue", "bad"); code == 0 {
		t.Fatal("invalid request accepted")
	}
	other := tunnel.NewPrivateKey()
	if _, code := hub.permit(t, other, "exit-sea-vpn-aaaaaaaa"); code != 0 {
		t.Fatal("test peer missing")
	}
	text, code := peer("issue", order)
	var reply struct{ Invite, State, Key string }
	if code != 0 || json.Unmarshal([]byte(text), &reply) != nil || reply.Invite == "" || reply.State != "pending" {
		t.Fatal("issue refused")
	}
	if _, code := peer("issue", order); code == 0 {
		t.Fatal("duplicate issued")
	}
	key := joinManaged(t, reply.Invite, until)
	waitManaged(t, func() (string, int) { return peer("status", order) }, key)
	if _, code = peer("retire", strings.Repeat("b", 32)); code != 0 {
		t.Fatal("empty retirement failed")
	}
	if text, _ = peer("status", order); !strings.Contains(text, string(key)) {
		t.Fatal("different order affected key")
	}
	if text, code = peer("retire", order); code != 0 || !strings.Contains(text, "absent") {
		t.Fatal("retire failed")
	}
	listed, _ := hub.ctl(t, "devices.list")
	original, _ := other.Public().MarshalText()
	if strings.Contains(listed, string(key)) || !strings.Contains(listed, string(original)) {
		t.Fatal("retired wrong device")
	}
}

func joinManaged(t *testing.T, invite string, until int64) []byte {
	t.Helper()
	state := stateDir(t)
	if run(context.Background(), []string{"join", "-state", state}, stdio{strings.NewReader(invite + "\n"), io.Discard, io.Discard}) != 0 {
		t.Fatal("join failed")
	}
	device := loadDevice(t, state)
	if !device.Expires.Equal(time.Unix(until, 0)) {
		t.Fatal("peer outlived lease")
	}
	key, _ := device.Key.Public().MarshalText()
	input, stop := io.Pipe()
	t.Cleanup(func() { stop.Close() })
	go run(context.Background(), []string{"device", "-state", state, "-stop-with-stdin"}, stdio{input, io.Discard, io.Discard})
	return key
}
func waitManaged(t *testing.T, status func() (string, int), key []byte) {
	t.Helper()
	deadline := time.Now().Add(25 * time.Second)
	for {
		text, code := status()
		if code != 0 || strings.Contains(text, "invite") {
			t.Fatal("status failed")
		}
		if strings.Contains(text, string(key)) {
			break
		}
		if time.Now().After(deadline) {
			t.Fatal("leased key never connected")
		}
		time.Sleep(150 * time.Millisecond)
	}
}

// openExit asks the hub for an exit on the device target for the device caller, until target gives its code.
func openExit(t *testing.T, hub runningHub, target, caller []byte) string {
	t.Helper()
	var code string
	deadline := time.Now().Add(40 * time.Second)
	for {
		text, status := hub.ctl(t, "exit.open", fmt.Sprintf(`{"target":%q,"caller":%q}`, target, caller))
		if status == 0 && json.Unmarshal([]byte(text), &code) == nil {
			return code
		}
		if time.Now().After(deadline) {
			t.Fatalf("exit unavailable, status %d", status)
		}
		time.Sleep(250 * time.Millisecond)
	}
}

// connectExit starts the proxy of the device of state through the exit of code; the channel gives the end of its run.
func connectExit(t *testing.T, state, code string) <-chan error {
	t.Helper()
	ctx, cancel := context.WithTimeout(t.Context(), 45*time.Second)
	t.Cleanup(cancel)
	r, w := io.Pipe()
	t.Cleanup(func() { r.Close() })
	done := make(chan error, 1)
	go func() {
		err := exit.Connect(ctx, exit.Client{State: state, Listen: "127.0.0.1:0", Code: code}, w)
		w.Close()
		done <- err
	}()
	if _, err := bufio.NewReader(r).ReadString('\n'); err != nil {
		t.Fatal("cannot reach exit")
	}
	return done
}

// revokeCaller revokes the device caller and waits until its proxy through the exit has ended.
func revokeCaller(t *testing.T, hub runningHub, caller []byte, done <-chan error) {
	t.Helper()
	if _, status := hub.ctl(t, "devices.revoke", fmt.Sprintf(`{"key":%q}`, caller)); status != 0 {
		t.Fatal("revoke failed")
	}
	select {
	case <-done:
	case <-time.After(30 * time.Second):
		t.Fatal("revocation left proxy running")
	}
}

func TestInternetExitThroughHub(t *testing.T) {
	hub := startHub(t)
	state, _ := startDevice(t, hub)
	caller, _ := loadDevice(t, state).Key.Public().MarshalText()
	open := func(target []byte) (string, int) {
		return hub.ctl(t, "exit.open", fmt.Sprintf(`{"target":%q,"caller":%q}`, target, caller))
	}
	if _, status := open(caller); status == 0 {
		t.Fatal("allowed own device")
	}
	unknown, _ := tunnel.NewPrivateKey().Public().MarshalText()
	if _, status := open(unknown); status == 0 {
		t.Fatal("allowed unknown device")
	}
	other, _ := startDevice(t, hub)
	target, _ := loadDevice(t, other).Key.Public().MarshalText()
	done := connectExit(t, state, openExit(t, hub, target, caller))
	revokeCaller(t, hub, caller, done)
}

// exitPeersOf is the count of devices that use the device link of state as an exit, as its status gives it.
func exitPeersOf(t *testing.T, state string) int {
	t.Helper()
	text, code := runningHub{state: state}.ctl(t, "status")
	var status struct{ ExitPeers *int }
	if err := json.Unmarshal([]byte(text), &status); code != 0 || err != nil || status.ExitPeers == nil {
		t.Fatalf("device status = %q, exit %d; want the count of exit peers", text, code)
	}
	return *status.ExitPeers
}

func TestUPD013TheDeviceLinkSaysHowManyDevicesUseItAsAnExit(t *testing.T) {
	hub := startHub(t)
	state, _ := startDevice(t, hub)
	other, _ := startDevice(t, hub)
	if got := exitPeersOf(t, other); got != 0 {
		t.Fatalf("before any exit: %d exit peers, want 0", got)
	}
	caller, _ := loadDevice(t, state).Key.Public().MarshalText()
	target, _ := loadDevice(t, other).Key.Public().MarshalText()
	done := connectExit(t, state, openExit(t, hub, target, caller))
	if got := exitPeersOf(t, other); got != 1 {
		t.Fatalf("one device goes out through the exit: %d exit peers, want 1", got)
	}
	revokeCaller(t, hub, caller, done)
	deadline := time.Now().Add(30 * time.Second)
	for got := exitPeersOf(t, other); got != 0; got = exitPeersOf(t, other) {
		if time.Now().After(deadline) {
			t.Fatalf("the device left the exit 30 s ago: %d exit peers, want 0", got)
		}
		time.Sleep(250 * time.Millisecond)
	}
}
