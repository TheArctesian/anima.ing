package main

import (
	"bufio"
	"encoding/json"
	"net"
	"os"
	"strings"
	"testing"
	"time"
)

func fake(p policy) (*adapter, error) {
	l, e := net.Listen("tcp4", "127.0.0.1:0")
	if e != nil {
		return nil, e
	}
	proxy := &relay{Listener: l, done: make(chan struct{})}
	go proxy.run()
	return &adapter{proxy: proxy, policy: p, stop: func() {}}, nil
}

func send(t *testing.T, s *router, r request, expected string) net.Conn {
	t.Helper()
	server, client := net.Pipe()
	go s.handle(server)
	client.SetDeadline(time.Now().Add(time.Second))
	if e := json.NewEncoder(client).Encode(r); e != nil {
		t.Fatal(e)
	}
	line, e := bufio.NewReader(client).ReadString('\n')
	if e != nil || line != expected+"\n" {
		t.Fatalf("want %s got %q %v", expected, line, e)
	}
	return client
}

func TestCrash(t *testing.T) {
	for _, kill := range []bool{true, false} {
		s := router{open: fake}
		r := request{Action: "attach", Port: 53001, policy: policy{KillSwitch: kill}}
		c := send(t, &s, r, "ready")
		send(t, &s, r, "busy").Close()
		c.Close()
		waitRelease(t, &s)
		if kill {
			send(t, &s, request{Action: "status"}, "blocked").Close()
			other := r
			other.Scope[0] = "different hub"
			send(t, &s, other, "policy").Close()
			s.Lock()
			addr := s.active.proxy.Addr().String()
			s.Unlock()
			denied, e := net.DialTimeout("tcp4", addr, time.Second)
			if e != nil {
				t.Fatal(e)
			}
			denied.SetDeadline(time.Now().Add(time.Second))
			if _, err := denied.Read(make([]byte, 1)); err == nil || os.IsTimeout(err) {
				t.Fatal("traffic not rejected")
			}
			denied.Close()
			c = send(t, &s, r, "ready")
			c.Write([]byte("!"))
			c.Read(make([]byte, 1))
			c.Close()
		}
		send(t, &s, request{Action: "status"}, "idle").Close()
	}
}

func TestRevisionIsAnsweredWhileHeld(t *testing.T) {
	s := router{open: fake}
	ask := request{Action: "revision"}
	want := strings.TrimSpace(revision)
	send(t, &s, ask, want).Close()
	held := send(t, &s, request{Action: "attach", Port: 53001}, "ready")
	defer held.Close()
	send(t, &s, ask, want).Close()
	send(t, &s, request{Action: "status"}, "busy").Close()
}

func TestProfile(t *testing.T) {
	for _, p := range []policy{{DNS: "localhost"}, {DNS: "127.0.0.1"}, {Bypass: []string{"::/0"}}, {Apps: []string{"bad\nname"}}, {Bypass: []string{"a\nPROFILE"}}} {
		if _, err := p.profile(13003); err == nil {
			t.Fatal("unsafe input")
		}
	}
	p := policy{DNS: "9.9.9.9", Apps: []string{"Example Browser"}, Bypass: []string{"10.0.0.1", "2001:db8::/64"}}
	data, err := p.profile(13003)
	if err != nil {
		t.Fatal(err)
	}
	if name := os.Getenv("ANIMA_TEST_PROFILE"); name != "" {
		if err = os.WriteFile(name, data, 0600); err != nil {
			t.Fatal(err)
		}
	}
	var config struct {
		Inbounds []struct{ Stack string }
		Route    struct{ Rules []struct{ Action string } }
	}
	if json.Unmarshal(data, &config) != nil || len(config.Route.Rules) != 4 || config.Route.Rules[1].Action != "hijack-dns" {
		t.Fatal("wrong priority")
	}
	// The system and mixed stacks return each TCP connection to the host as a new incoming
	// connection, which a firewall that refuses incoming traffic drops.
	if len(config.Inbounds) != 1 || config.Inbounds[0].Stack != "gvisor" {
		t.Fatal("TCP depends on the host firewall")
	}
}

func waitRelease(t *testing.T, s *router) {
	t.Helper()
	deadline := time.Now().Add(time.Second)
	for {
		s.Lock()
		a := s.active
		released := a == nil || a.owner == nil
		s.Unlock()
		if released {
			break
		}
		if time.Now().After(deadline) {
			t.Fatal("stuck lease")
		}
		time.Sleep(time.Millisecond)
	}
}
