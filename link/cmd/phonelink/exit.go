package main

import (
	"context"
	"encoding/json"
	"errors"
	"net/netip"
	"strings"
	"sync"
	"time"

	"github.com/TheArctesian/anima/link/exit"
)

// The phone adapter owns one Link exit. No process spawning or persistent
// credentials beyond the existing Link identity. The OS owns routing.
type phoneExit struct {
	mu     sync.Mutex
	cancel context.CancelFunc
	ready  chan string
	done   chan struct{}
	sample json.RawMessage
	local  string
}

var mobile struct {
	sync.Mutex
	active *phoneExit
}
var errExit = errors.New("phone exit unavailable")

func (p *phoneExit) Write(data []byte) (int, error) {
	p.mu.Lock()
	defer p.mu.Unlock()
	if p.local == "" {
		addr, err := netip.ParseAddrPort(strings.TrimSpace(string(data)))
		if err != nil || !addr.Addr().IsLoopback() {
			return 0, errExit
		}
		p.local = addr.String()
		p.ready <- p.local
	} else if json.Valid(data) {
		p.sample = append(json.RawMessage(nil), data...)
	}
	return len(data), nil
}

func openExit(state, offer string, lookup bool) (started, error) {
	if len(offer) == 0 || len(offer) > 16000 {
		return started{}, errExit
	}
	ctx, cancel := context.WithCancel(context.Background())
	p := &phoneExit{cancel: cancel, ready: make(chan string, 1), done: make(chan struct{})}
	mobile.Lock()
	if mobile.active != nil {
		mobile.Unlock()
		cancel()
		return started{}, errExit
	}
	mobile.active = p
	mobile.Unlock()
	go func() {
		defer close(p.done)
		defer cancel()
		_ = exit.Connect(ctx, exit.Client{State: state, Listen: "127.0.0.1:0", Code: offer, Stats: true, Lookup: lookup}, p)
		mobile.Lock()
		if mobile.active == p {
			mobile.active = nil
		}
		mobile.Unlock()
	}()
	select {
	case addr := <-p.ready:
		return started{Local: addr}, nil
	case <-p.done:
	case <-time.After(35 * time.Second):
		cancel()
	}
	return started{}, errExit
}

func exitStats() json.RawMessage {
	mobile.Lock()
	p := mobile.active
	mobile.Unlock()
	if p == nil {
		return nil
	}
	p.mu.Lock()
	defer p.mu.Unlock()
	return p.sample
}

func stopExit() {
	mobile.Lock()
	p := mobile.active
	mobile.Unlock()
	if p != nil {
		p.cancel()
		select {
		case <-p.done:
		case <-time.After(5 * time.Second):
		}
	}
}
