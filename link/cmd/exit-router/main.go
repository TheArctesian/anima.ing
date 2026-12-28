// Command exit-router owns one privileged adapter for one local account.
package main

import (
	"bufio"
	_ "embed"
	"encoding/json"
	"io"
	"net"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"sync"
	"time"
)

// The desktop replaces an installed service whose revision is lower than the one it carries.
// Raise it with each change that an installed service must receive.
//
//go:embed revision.txt
var revision string

type router struct {
	sync.Mutex
	active *adapter
	open   func(policy) (*adapter, error)
}
type adapter struct {
	policy
	proxy *relay
	owner net.Conn
	stop  func()
}

func open(p policy) (*adapter, error) {
	listener, err := net.Listen("tcp4", "127.0.0.1:0")
	if err != nil {
		return nil, err
	}
	proxy := &relay{Listener: listener, done: make(chan struct{})}
	data, err := p.profile(listener.Addr().(*net.TCPAddr).Port)
	if err != nil {
		listener.Close()
		return nil, err
	}
	path := home + "/tun.json"
	if err = os.WriteFile(path, data, 0600); err != nil {
		listener.Close()
		return nil, err
	}
	self, err := os.Executable()
	if err != nil {
		listener.Close()
		return nil, err
	}
	cmd := exec.Command(filepath.Join(filepath.Dir(self), binary), "run", "-c", path)
	cmd.Dir = home
	if err = cmd.Start(); err != nil {
		listener.Close()
		return nil, err
	}
	go proxy.run()
	done := make(chan struct{})
	go func() { cmd.Wait(); close(done) }()
	a := &adapter{policy: p, proxy: proxy, stop: func() {
		if cmd.Process.Signal(os.Interrupt) != nil {
			cmd.Process.Kill()
		}
		select {
		case <-done:
		case <-time.After(4 * time.Second):
			cmd.Process.Kill()
			<-done
		}
	}}
	go func() { <-done; listener.Close() }()
	return a, nil
}

func (s *router) close() {
	a := s.active
	if a == nil {
		return
	}
	s.active = nil
	a.proxy.set(0)
	a.proxy.Close()
	if a.owner != nil {
		a.owner.Close()
	}
	a.stop()
}

func (s *router) attach(c net.Conn, r request) (string, *adapter) {
	if r.Action == "revision" {
		return strings.TrimSpace(revision), nil
	}
	s.Lock()
	defer s.Unlock()
	a := s.active
	if r.Action == "status" {
		if a == nil {
			return "idle", nil
		}
		if a.owner == nil {
			return "blocked", nil
		}
		return "busy", nil
	}
	if a != nil && a.owner != nil {
		return "busy", nil
	}
	if r.Action == "stop" {
		s.close()
		return "idle", nil
	}
	if r.Action != "attach" || r.Port < 1024 {
		return "error", nil
	}
	if a == nil {
		var err error
		a, err = s.open(r.policy)
		if err != nil {
			return "error", nil
		}
		s.active = a
		go s.monitor(a)
	} else if !a.policy.same(r.policy) {
		return "policy", nil
	}
	a.owner = c
	a.proxy.set(r.Port)
	return "ready", a
}

func (s *router) monitor(a *adapter) {
	// The listener is closed when the routing engine exits.
	<-a.proxy.done
	s.Lock()
	defer s.Unlock()
	if s.active == a {
		s.close()
	}
}

func (s *router) handle(c net.Conn) {
	defer c.Close()
	c.SetDeadline(time.Now().Add(10 * time.Second))
	reader := bufio.NewReaderSize(c, 16384)
	line, err := reader.ReadSlice('\n')
	var r request
	if err != nil || json.Unmarshal(line, &r) != nil {
		return
	}
	answer, a := s.attach(c, r)
	_, err = io.WriteString(c, answer+"\n")
	if a == nil {
		return
	}
	c.SetDeadline(time.Time{})
	var b byte
	if err == nil {
		b, err = reader.ReadByte()
	}
	s.Lock()
	defer s.Unlock()
	if s.active != a || a.owner != c {
		return
	}
	a.owner = nil
	a.proxy.set(0)
	if !a.KillSwitch || (err == nil && b == '!') {
		s.close()
	}
}

func accept(l net.Listener) error {
	s := router{open: open}
	for {
		c, e := l.Accept()
		if e != nil {
			s.Lock()
			s.close()
			s.Unlock()
			return e
		}
		go s.handle(c)
	}
}
