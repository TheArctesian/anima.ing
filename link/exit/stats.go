package exit

import (
	"context"
	"encoding/json"
	"io"
	"net"
	"net/http"
	"net/netip"
	"strings"
	"sync/atomic"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
)

type traffic struct {
	down atomic.Uint64
	up   atomic.Uint64
}

type measured struct {
	net.Conn
	total *traffic
}

func (c measured) Read(data []byte) (int, error) {
	n, err := c.Conn.Read(data)
	c.total.down.Add(uint64(n))
	return n, err
}

func (c measured) Write(data []byte) (int, error) {
	n, err := c.Conn.Write(data)
	c.total.up.Add(uint64(n))
	return n, err
}

// Look up only the exit address. No local resolver, proxy environment or redirect.
func publicAddress(ctx context.Context, device *tunnel.Device) string {
	transport := &http.Transport{DisableKeepAlives: true, DialContext: func(ctx context.Context, _, addr string) (net.Conn, error) {
		return dial(ctx, device, "tcp", addr)
	}}
	return lookupAddress(ctx, transport)
}

func lookupAddress(ctx context.Context, transport http.RoundTripper) string {
	client := http.Client{Transport: transport, Timeout: 10 * time.Second, CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}
	request, err := http.NewRequestWithContext(ctx, http.MethodGet, "https://api64.ipify.org", nil)
	if err != nil {
		return ""
	}
	response, err := client.Do(request)
	if err != nil {
		return ""
	}
	defer response.Body.Close()
	body, err := io.ReadAll(io.LimitReader(response.Body, 65))
	if err != nil || response.StatusCode != 200 || len(body) > 64 {
		return ""
	}
	ip, err := netip.ParseAddr(strings.TrimSpace(string(body)))
	if err != nil || !public(ip) {
		return ""
	}
	return ip.String()
}

func measurePath(ctx context.Context, device *tunnel.Device, ms *atomic.Uint64) {
	for {
		probe, cancel := context.WithTimeout(ctx, 4*time.Second)
		route, err := device.Path(probe)
		cancel()
		if err == nil && route.Latency > 0 {
			ms.Store(uint64(max(1, route.Latency.Milliseconds())))
		} else {
			ms.Store(0)
		}
		select {
		case <-ctx.Done():
			return
		case <-time.After(30 * time.Second):
		}
	}
}

type sample struct {
	Latency  uint64 `json:"latency"`
	Download uint64 `json:"download"`
	Upload   uint64 `json:"upload"`
	Address  string `json:"address"`
}

func (t *traffic) report(ctx context.Context, device *tunnel.Device, out io.Writer, lookup bool) {
	var latency atomic.Uint64
	go measurePath(ctx, device, &latency)
	address := make(chan string, 1)
	if lookup {
		go func() { address <- publicAddress(ctx, device) }()
	}
	ticker := time.NewTicker(time.Second)
	defer ticker.Stop()
	encoder := json.NewEncoder(out)
	var ip string
	for {
		select {
		case <-ctx.Done():
			return
		case ip = <-address:
		case <-ticker.C:
		}
		if encoder.Encode(sample{latency.Load(), t.down.Load(), t.up.Load(), ip}) != nil {
			return
		}
	}
}
