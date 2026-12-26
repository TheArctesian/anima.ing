package main

import (
	"bufio"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"os"
	"strings"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/directsession"
	"github.com/TheArctesian/anima/link/directsession/testgateway"
	"github.com/TheArctesian/anima/link/exit"
	"github.com/TheArctesian/anima/link/statedir"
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

// placeGateway puts the stand-in for `anima-gateway` beside this program, where the device link looks for it.
func placeGateway(t *testing.T) {
	t.Helper()
	own, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	gateway := directsession.InstalledGateway()
	if err := os.Link(own, gateway); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { os.Remove(gateway) })
}

// asked is a direct session as the hub asks for it: two link addresses and the key of the viewer.
type asked struct{ device, client, viewer string }

// askSession asks the hub's link for a direct session, and gives the word and the control stream after it.
func askSession(t *testing.T, hub runningHub, session asked) (string, net.Conn, *bufio.Reader) {
	t.Helper()
	ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
	defer cancel()
	control, err := statedir.Dial(ctx, hub.state, dialSocket)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { control.Close() })
	_ = control.SetDeadline(time.Now().Add(40 * time.Second))
	if _, err := fmt.Fprintf(control, "session %s %s %s\n", session.device, session.client, session.viewer); err != nil {
		t.Fatal(err)
	}
	lines := bufio.NewReader(control)
	word, err := lines.ReadString('\n')
	if err != nil {
		t.Fatal(err)
	}
	return strings.TrimSpace(word), control, lines
}

func TestLNK004TheRevocationOfTheClientEndsItsDirectSession(t *testing.T) {
	hub := startHub(t)
	_, device := connected(t, hub)
	key, client := enrolled(t, hub)
	placeGateway(t)
	viewer, _ := tunnel.NewPrivateKey().Public().MarshalText()
	unknown := asked{device, "fd41:4e49:4d41::7", string(viewer)}
	for name, session := range map[string]asked{"unknown client": unknown, "same device": {device, device, string(viewer)}} {
		if word, _, _ := askSession(t, hub, session); word != "refused" {
			t.Errorf("%s: the dial socket said %q, want refused", name, word)
		}
	}
	word, control, lines := askSession(t, hub, asked{device, client, string(viewer)})
	if word != "ok" {
		t.Fatalf("the dial socket said %q, want ok", word)
	}
	if _, err := testgateway.Offered(lines); err != nil {
		t.Fatal(err)
	}
	if text, code := hub.ctl(t, "devices.revoke", fmt.Sprintf(`{"key":%q}`, key)); code != 0 {
		t.Fatalf("devices.revoke: %q", text)
	}
	_ = control.SetReadDeadline(time.Now().Add(3 * time.Second))
	if _, err := io.Copy(io.Discard, lines); err != nil {
		t.Fatalf("the control stream is open 3 s after the revocation of the client: %v", err)
	}
}

func TestDRS008TheCommandsCarryADirectSession(t *testing.T) {
	hub := startHub(t)
	state, device := connected(t, hub)
	_, caller := enrolled(t, hub)
	input, orders := io.Pipe()
	output, printed := io.Pipe()
	ended := make(chan int, 1)
	go func() {
		ended <- run(t.Context(), []string{"session", "-state", state}, stdio{input, printed, io.Discard})
		printed.Close()
	}()
	says := bufio.NewReader(output)
	line := func() string {
		t.Helper()
		text, err := says.ReadString('\n')
		if err != nil {
			t.Fatalf("the viewer ended: %v", err)
		}
		return strings.TrimSpace(text)
	}
	session := asked{device, caller, line()}

	if word, _, _ := askSession(t, hub, session); word != "refused" {
		t.Fatalf("a device with no gateway program said %q, want refused", word)
	}
	placeGateway(t)
	word, control, lines := askSession(t, hub, session)
	if word != "ok" {
		t.Fatalf("the dial socket said %q, want ok", word)
	}
	address, err := testgateway.Offered(lines)
	if err != nil {
		t.Fatal(err)
	}
	fmt.Fprintln(orders, address.Reveal())
	client, err := net.Dial("tcp", line())
	if err != nil {
		t.Fatal(err)
	}
	defer client.Close()
	// The owner did not open the port, so the link does not connect to it for a direct session either.
	fmt.Fprintln(control, `{"port":5900}`)
	rest, err := io.ReadAll(lines)
	if want := testgateway.Redeem + "\n" + testgateway.Closed + "\n"; err != nil || string(rest) != want {
		t.Fatalf("the device said %q (%v), want %q", rest, err, want)
	}
	client.Close()
	select {
	case code := <-ended:
		if code != 0 {
			t.Errorf("the viewer ended with the code %d", code)
		}
	case <-time.After(20 * time.Second):
		t.Fatal("the viewer still runs 20 s after the session")
	}
}
