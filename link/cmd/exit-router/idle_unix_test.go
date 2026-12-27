//go:build !windows

package main

import (
	"net"
	"path/filepath"
	"testing"
)

func TestIdleRefusesAServiceThatHoldsAnAdapter(t *testing.T) {
	path := filepath.Join(t.TempDir(), "control")
	if !idle(path) {
		t.Fatal("an absent service must not stop an installation")
	}
	l, err := net.Listen("unix", path)
	if err != nil {
		t.Fatal(err)
	}
	defer l.Close()
	s := router{open: fake}
	go func() {
		for {
			c, e := l.Accept()
			if e != nil {
				return
			}
			go s.handle(c)
		}
	}()
	if !idle(path) {
		t.Fatal("no adapter is held")
	}
	held := send(t, &s, request{Action: "attach", Port: 53001, policy: policy{KillSwitch: true}}, "ready")
	if idle(path) {
		t.Fatal("a VPN is connected")
	}
	held.Close()
	waitRelease(t, &s)
	if idle(path) {
		t.Fatal("the kill switch holds the adapter")
	}
}
