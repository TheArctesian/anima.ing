package iosnode

import (
	"context"
	"encoding/binary"
	"encoding/json"
	"errors"
	"io"
	"net"
	"sync"
	"time"

	"github.com/TheArctesian/anima/link/androidnode"
	"github.com/TheArctesian/anima/link/devicelink"
)

// Session is tied to one link. A background transition invalidates the grant
// even if iOS suspends the process before it can clean up.
type Session struct {
	mu         sync.Mutex
	epoch      func() uint64
	foreground uint64
	grant      uint64
	expiry     time.Time
	jobs       []*receipt
	slots      chan struct{}
}

// Attach reserves only the operator control port, never a LAN listener.
func Attach(config *devicelink.Config, epoch func() uint64) *Session {
	s := &Session{epoch: epoch, slots: make(chan struct{}, 4)}
	config.PermitPort = func(port uint16) context.Context {
		if port != androidnode.AndroidControlPort || !s.Enabled() {
			return nil
		}
		return context.Background()
	}
	config.Service = s.open
	return s
}

// Set changes local consent. A zero expiry revokes all outstanding work.
func (s *Session) Set(expiry time.Time) bool {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.clear()
	s.foreground = s.epoch()
	s.expiry = expiry
	return s.allowed()
}
func (s *Session) clear() { s.grant++; s.jobs = nil; s.expiry = time.Time{} }
func (s *Session) allowed() bool {
	if s.foreground == 0 || s.foreground != s.epoch() || !time.Now().Before(s.expiry) {
		if !s.expiry.IsZero() {
			s.clear()
		}
		return false
	}
	return true
}

// Enabled checks a grant without extending it.
func (s *Session) Enabled() bool { s.mu.Lock(); defer s.mu.Unlock(); return s.allowed() }
func (s *Session) open(port uint16) (net.Conn, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if port != androidnode.AndroidControlPort || !s.allowed() {
		return nil, errors.New("iOS jobs disabled")
	}
	select {
	case s.slots <- struct{}{}:
	default:
		return nil, errors.New("busy")
	}
	a, b := net.Pipe()
	go s.serve(b, s.grant)
	return a, nil
}
func (s *Session) serve(c net.Conn, grant uint64) {
	defer func() { _ = c.Close(); <-s.slots }()
	_ = c.SetDeadline(time.Now().Add(5 * time.Second))
	var h [6]byte
	if _, err := io.ReadFull(c, h[:]); err != nil || h[0] != 'M' || h[1] > 16 {
		return
	}
	size := binary.BigEndian.Uint32(h[2:])
	if size > 65536 {
		return
	}
	data := make([]byte, int(h[1])+int(size))
	if _, err := io.ReadFull(c, data); err != nil {
		return
	}
	code, body := s.reply(grant, string(data[:h[1]]), data[h[1]:])
	binary.BigEndian.PutUint16(h[:], uint16(code))
	binary.BigEndian.PutUint32(h[2:], uint32(len(body)))
	_, _ = c.Write(append(h[:], body...))
}
func (s *Session) reply(grant uint64, action string, payload []byte) (int, []byte) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.grant != grant || !s.allowed() {
		return 403, nil
	}
	if code := s.change(action, payload); code != 200 {
		return code, nil
	}
	jobs := s.jobs
	if action == "status" {
		jobs = nil
	}
	if jobs == nil {
		jobs = []*receipt{}
	}
	body, err := json.Marshal(map[string]any{"active": "ios", "installed": []string{}, "bundled": []string{}, "running": []string{}, "jobs": jobs, "paused": false})
	if err != nil || len(body) > 65536 {
		return 500, nil
	}
	return 200, body
}
