package tunnel

import (
	"context"
	"net"
	"net/netip"
	"time"

	"github.com/tailscale/tailcat"
)

// StartExit gives only this dedicated listener internet forwarding. A normal
// hub must never expose the network of its host to enrolled devices.
func StartExit(ctx context.Context, cfg HubConfig, dial func(context.Context, string, netip.AddrPort) (net.Conn, error)) (*Hub, error) {
	if dial == nil {
		return nil, ErrNoAdmit
	}
	server := &tailcat.Server{}
	connect := func(network string, dst netip.AddrPort) net.Conn {
		limit, cancel := context.WithTimeout(context.Background(), 10*time.Second)
		defer cancel()
		conn, err := dial(limit, network, dst)
		if err != nil {
			return nil
		}
		return conn
	}
	server.OnTCPForward = func(dst netip.AddrPort) func(net.Conn) {
		return func(peer net.Conn) {
			defer peer.Close()
			if remote := connect("tcp", dst); remote != nil {
				defer remote.Close()
				Join(peer, remote)
			}
		}
	}
	server.OnUDPForward = func(dst netip.AddrPort) func(tailcat.ConnPacketConn) {
		return func(peer tailcat.ConnPacketConn) {
			defer peer.Close()
			remote := connect("udp", dst)
			if remote == nil {
				return
			}
			defer remote.Close()
			if packets, ok := remote.(tailcat.ConnPacketConn); ok {
				tailcat.ProxyPacketConns(peer, packets)
			}
		}
	}
	return startServer(ctx, cfg, server)
}

// DialExit carries one TCP stream or connected UDP flow to a numeric destination.
func (d *Device) DialExit(ctx context.Context, network string, dst netip.AddrPort) (net.Conn, error) {
	switch network {
	case "tcp":
		return d.client.DialTCP(ctx, dst)
	case "udp":
		return d.client.DialUDP(ctx, dst)
	default:
		return nil, net.UnknownNetworkError(network)
	}
}
