// Package exit connects a local SOCKS client to a private Anima Link exit.
package exit

import (
	"context"
	"errors"
	"net"
	"net/netip"
	"strconv"
	"strings"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
	"tailscale.com/net/socks5"
)

var errDestination = errors.New("exit: destination unavailable")

// Deny non-public ranges including cloud metadata, shared carrier space,
// transition addresses and documentation networks on both ends of the link.
var excluded = []netip.Prefix{
	netip.MustParsePrefix("0.0.0.0/8"), netip.MustParsePrefix("100.64.0.0/10"),
	netip.MustParsePrefix("192.0.0.0/24"), netip.MustParsePrefix("192.0.2.0/24"),
	netip.MustParsePrefix("192.88.99.0/24"), netip.MustParsePrefix("198.18.0.0/15"),
	netip.MustParsePrefix("198.51.100.0/24"), netip.MustParsePrefix("203.0.113.0/24"),
	netip.MustParsePrefix("240.0.0.0/4"), netip.MustParsePrefix("2001::/23"),
	netip.MustParsePrefix("2001:db8::/32"), netip.MustParsePrefix("2002::/16"),
	netip.MustParsePrefix("3fff::/20"),
}

func public(ip netip.Addr) bool {
	ip = ip.Unmap()
	if !ip.IsGlobalUnicast() || ip.IsPrivate() || ip.Zone() != "" {
		return false
	}
	if ip.Is6() && !netip.MustParsePrefix("2000::/3").Contains(ip) {
		return false
	}
	for _, block := range excluded {
		if block.Contains(ip) {
			return false
		}
	}
	return true
}

// Internet is the outbound dialer of a dedicated exit.
func Internet(ctx context.Context, network string, dst netip.AddrPort) (net.Conn, error) {
	if !public(dst.Addr()) || dst.Port() == 0 {
		return nil, errDestination
	}
	return (&net.Dialer{}).DialContext(ctx, network, dst.String())
}

// Resolve names through the chosen peer. A failed tunnel must not fall back
// to the client's ordinary name server.
func resolve(ctx context.Context, device *tunnel.Device, host string) ([]netip.Addr, error) {
	if ip, err := netip.ParseAddr(host); err == nil {
		return []netip.Addr{ip.Unmap()}, nil
	}
	resolver := net.Resolver{PreferGo: true, Dial: func(ctx context.Context, _, _ string) (net.Conn, error) {
		return device.DialExit(ctx, "tcp", netip.MustParseAddrPort("1.1.1.1:53"))
	}}
	return resolver.LookupNetIP(ctx, "ip", strings.TrimSuffix(host, ".")+".")
}

func dial(ctx context.Context, device *tunnel.Device, network, address string) (net.Conn, error) {
	host, port, err := net.SplitHostPort(address)
	if err != nil {
		return nil, errDestination
	}
	number, err := strconv.ParseUint(port, 10, 16)
	if err != nil || number == 0 {
		return nil, errDestination
	}
	addresses, err := resolve(ctx, device, host)
	if err != nil {
		return nil, errDestination
	}
	for _, ip := range addresses {
		if !public(ip) {
			continue
		}
		conn, err := device.DialExit(ctx, network, netip.AddrPortFrom(ip.Unmap(), uint16(number)))
		if err == nil {
			return conn, nil
		}
	}
	return nil, errDestination
}

// Serve accepts requests only on a caller-owned loopback listener.
func Serve(ctx context.Context, device *tunnel.Device, listener net.Listener) error {
	return serve(ctx, device, listener, nil)
}

func serve(ctx context.Context, device *tunnel.Device, listener net.Listener, total *traffic) error {
	addr, ok := listener.Addr().(*net.TCPAddr)
	if !ok || !addr.IP.IsLoopback() {
		return errDestination
	}
	stop := context.AfterFunc(ctx, func() { _ = listener.Close() })
	defer stop()
	server := socks5.Server{Logf: func(string, ...any) {}, Dialer: func(request context.Context, network, address string) (net.Conn, error) {
		limit, cancel := context.WithTimeout(request, 10*time.Second)
		defer cancel()
		conn, err := dial(limit, device, network, address)
		if err != nil || total == nil {
			return conn, err
		}
		return measured{conn, total}, nil
	}}
	err := server.Serve(listener)
	if ctx.Err() != nil {
		return nil
	}
	return err
}
