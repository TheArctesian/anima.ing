package main

import (
	"context"
	"errors"
	"fmt"
	"net"
	"net/http"
	"strconv"
	"strings"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
)

// node is the compute node of the spike: a Tailcat server of its own whose model port is joined to a loopback model.
type node struct {
	hub      *tunnel.Hub
	model    *http.Server
	listener net.Listener
}

// startNode starts the loopback model and the node's server on the relay; admit is the node's own list of callers.
func startNode(ctx context.Context, relay tunnel.Relay, admit func(tunnel.DeviceKey) bool) (*node, error) {
	local, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return nil, err
	}
	model := &http.Server{Handler: modelRoutes(), ReadHeaderTimeout: 10 * time.Second}
	go func() { _ = model.Serve(local) }()
	startCtx, cancel := context.WithTimeout(ctx, 60*time.Second)
	defer cancel()
	started := time.Now()
	hub, err := tunnel.StartHub(startCtx, tunnel.HubConfig{
		Key:          tunnel.NewPrivateKey(),
		PresharedKey: tunnel.NewPresharedKey(),
		Relay:        relay,
		Admit:        admit,
	})
	if err != nil {
		_ = model.Close()
		return nil, fmt.Errorf("the node's server: %w", err)
	}
	fmt.Printf("node: the server started in %s\n", since(started))
	listener, err := hub.Listen(modelPort)
	if err != nil {
		_ = hub.Close()
		_ = model.Close()
		return nil, err
	}
	go join(listener, local.Addr().String())
	return &node{hub: hub, model: model, listener: listener}, nil
}

// join gives each stream of an admitted caller to the loopback model; the model listens on loopback only (SEC-C-001).
func join(listener net.Listener, model string) {
	for {
		stream, err := listener.Accept()
		if err != nil {
			return
		}
		go func() {
			local, err := net.Dial("tcp", model)
			if err != nil {
				_ = stream.Close()
				return
			}
			tunnel.Join(stream, local)
		}()
	}
}

func (n *node) Close() error {
	return errors.Join(n.listener.Close(), n.hub.Close(), n.model.Close())
}

// modelRoutes stands in for a model server: /stream sends tokens as server-sent events, /bulk sends bytes.
func modelRoutes() http.Handler {
	routes := http.NewServeMux()
	routes.HandleFunc("/stream", func(w http.ResponseWriter, r *http.Request) {
		chunks := number(r, "chunks", 64)
		gap := time.Duration(number(r, "gap", 0)) * time.Millisecond
		w.Header().Set("Content-Type", "text/event-stream")
		flusher, _ := w.(http.Flusher)
		for i := range chunks {
			if _, err := fmt.Fprintf(w, "data: {\"token\":\"t%04d\"}\n\n", i); err != nil {
				return
			}
			if flusher != nil {
				flusher.Flush()
			}
			time.Sleep(gap)
		}
		_, _ = w.Write([]byte("data: [DONE]\n\n"))
	})
	routes.HandleFunc("/bulk", func(w http.ResponseWriter, r *http.Request) {
		block := []byte(strings.Repeat("x", 64*1024))
		for left := number(r, "bytes", 1<<20); left > 0; left -= len(block) {
			if _, err := w.Write(block[:min(left, len(block))]); err != nil {
				return
			}
		}
	})
	return routes
}

func number(r *http.Request, name string, fallback int) int {
	value, err := strconv.Atoi(r.URL.Query().Get(name))
	if err != nil || value < 0 {
		return fallback
	}
	return value
}
