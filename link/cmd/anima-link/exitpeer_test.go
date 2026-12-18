package main

import (
	"context"
	"encoding/json"
	"fmt"
	"io"
	"strings"
	"testing"
	"time"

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
