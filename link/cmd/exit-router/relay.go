package main

import (
	"context"
	"io"
	"net"
	"strconv"
	"sync"
	"time"
)

// Keep the SOCKS address owned by the service across crashes. A stale port
// belonging to the old desktop must never receive traffic after lease loss.
type relay struct {
	net.Listener
	done   chan struct{}
	mu     sync.Mutex
	port   uint16
	ctx    context.Context
	cancel context.CancelFunc
}

func (r *relay) set(port uint16) {
	r.mu.Lock()
	defer r.mu.Unlock()
	if r.cancel != nil {
		r.cancel()
	}
	r.ctx, r.cancel = context.WithCancel(context.Background())
	r.port = port
}

func (r *relay) run() {
	defer close(r.done)
	for {
		client, err := r.Accept()
		if err != nil {
			return
		}
		r.mu.Lock()
		ctx, port := r.ctx, r.port
		r.mu.Unlock()
		if port == 0 {
			client.Close()
			continue
		}
		go forward(ctx, client, port)
	}
}

func forward(ctx context.Context, client net.Conn, port uint16) {
	defer client.Close()
	d := net.Dialer{Timeout: 3 * time.Second}
	upstream, err := d.DialContext(ctx, "tcp", net.JoinHostPort("127.0.0.1", strconv.Itoa(int(port))))
	if err != nil {
		return
	}
	defer upstream.Close()
	stop := context.AfterFunc(ctx, func() { client.Close(); upstream.Close() })
	defer stop()
	go func() { io.Copy(upstream, client); upstream.Close() }()
	io.Copy(client, upstream)
}
