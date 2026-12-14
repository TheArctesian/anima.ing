// Package androidnode connects Android workloads to the paired hub over the private link.
package androidnode

import (
	"bufio"
	"context"
	"errors"
	"io"
	"net"
	"net/http"
	"time"

	"github.com/TheArctesian/anima/link/devicelink"
)

// nodePort exists only in the authenticated device link. No Android socket is bound.
const nodePort = 47101

// AndroidControlPort is reserved for the paired hub operator. It is never a TCP listener.
const AndroidControlPort = 47103

// Enable offers health and active workloads only over the private link.
func Enable(config *devicelink.Config) {
	path := workloadPath(config.DaemonSocket)
	config.PermitPort = func(port uint16) context.Context {
		if port != nodePort && !((port == workloadPort || port == AndroidControlPort) && path != "") {
			return nil
		}
		return context.Background()
	}
	config.Service = func(port uint16) (net.Conn, error) {
		if port == AndroidControlPort && path != "" {
			return net.DialTimeout("unix", path, time.Second)
		}
		if port == workloadPort && path != "" {
			return openWorkload(path)
		}
		return nodeService(port)
	}
}

func nodeService(port uint16) (net.Conn, error) {
	if port != nodePort {
		return nil, errors.New("unknown node service")
	}
	client, server := net.Pipe()
	go serveHealth(server)
	return client, nil
}

// Answer one bounded request. No identifiers, credentials or local files are served.
func serveHealth(conn net.Conn) {
	defer conn.Close()
	_ = conn.SetDeadline(time.Now().Add(5 * time.Second))
	req, err := http.ReadRequest(bufio.NewReader(io.LimitReader(conn, 8192)))
	if err != nil {
		return
	}
	status := "404 Not Found"
	if req.RequestURI == "/health" && (req.Method == http.MethodGet || req.Method == http.MethodHead) {
		status = "204 No Content"
	}
	_, _ = io.WriteString(conn, "HTTP/1.1 "+status+"\r\nConnection: close\r\nCache-Control: no-store\r\nContent-Length: 0\r\n\r\n")
}
