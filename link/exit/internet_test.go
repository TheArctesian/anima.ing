package exit_test

import (
	"context"
	"io"
	"net"
	"net/netip"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/exit"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
	"golang.org/x/net/proxy"
)

func TestMain(m *testing.M) { testbed.Main(m) }

func TestRefuseNonInternet(t *testing.T) {
	for _, ip := range []string{"127.0.0.1", "::1", "169.254.169.254", "10.0.2.3", "::ffff:192.168.1.1", "100.64.0.1", "fd00::1", "64:ff9b::a00:1"} {
		dst := netip.AddrPortFrom(netip.MustParseAddr(ip), 53)
		if c, err := exit.Internet(t.Context(), "udp", dst); err == nil {
			c.Close()
			t.Errorf("forwarded %s", ip)
		}
	}
}

func TestExit(t *testing.T) {
	ctx, cancel := context.WithTimeout(t.Context(), 30*time.Second)
	defer cancel()
	caller := tunnel.NewPrivateKey()
	cfg := tunnel.HubConfig{Key: tunnel.NewPrivateKey(), PresharedKey: tunnel.NewPresharedKey(), Relay: testbed.StartRelay(t), Admit: func(key tunnel.DeviceKey) bool { return key == caller.Public() }}
	sink, err := net.ListenUDP("udp4", &net.UDPAddr{IP: net.IPv4(127, 0, 0, 1)})
	if err != nil {
		t.Fatal(err)
	}
	defer sink.Close()
	hub, err := tunnel.StartExit(ctx, cfg, func(_ context.Context, network string, dst netip.AddrPort) (net.Conn, error) {
		if network == "udp" && dst.String() == "[2001:db8::5]:443" {
			return net.DialUDP("udp4", nil, sink.LocalAddr().(*net.UDPAddr))
		}
		if network != "tcp" || dst.String() != "8.8.8.8:443" {
			return nil, net.ErrClosed
		}
		one, two := net.Pipe()
		go func() { defer two.Close(); _, _ = io.Copy(two, two) }()
		return one, nil
	})
	if err != nil {
		t.Fatal(err)
	}
	defer hub.Close()
	client, err := tunnel.NewDevice(tunnel.DeviceConfig{Key: caller, Hub: hub.Address()})
	if err != nil {
		t.Fatal(err)
	}
	defer client.Close()
	if err := client.Register(ctx); err != nil {
		t.Fatal(err)
	}
	checkProxy(t, client)
	checkDatagrams(t, client, sink)
}

func checkDatagrams(t *testing.T, client *tunnel.Device, sink *net.UDPConn) {
	t.Helper()
	packet, err := client.DialExit(t.Context(), "udp", netip.MustParseAddrPort("[2001:db8::5]:443"))
	if err != nil {
		t.Fatal(err)
	}
	defer packet.Close()
	_ = sink.SetDeadline(time.Now().Add(5 * time.Second))
	if _, err = packet.Write([]byte("from caller")); err != nil {
		t.Fatal(err)
	}
	buf := make([]byte, 64)
	n, addr, err := sink.ReadFromUDP(buf)
	if err != nil || string(buf[:n]) != "from caller" {
		t.Fatalf("UDP delivery: %v", err)
	}
	_, _ = sink.WriteToUDP([]byte("from exit"), addr)
	_ = packet.SetDeadline(time.Now().Add(5 * time.Second))
	n, err = packet.Read(buf)
	if err != nil || string(buf[:n]) != "from exit" {
		t.Fatalf("UDP reply: %v", err)
	}
}

func checkProxy(t *testing.T, client *tunnel.Device) {
	t.Helper()
	ln, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	defer ln.Close()
	go func() { _ = exit.Serve(t.Context(), client, ln) }()
	socks, err := proxy.SOCKS5("tcp", ln.Addr().String(), nil, &net.Dialer{Timeout: 5 * time.Second})
	if err != nil {
		t.Fatal(err)
	}
	if c, err := socks.Dial("tcp", "127.0.0.1:80"); err == nil {
		c.Close()
		t.Fatal("accepted loopback")
	}
	c, err := socks.Dial("tcp", "8.8.8.8:443")
	if err != nil {
		t.Fatal(err)
	}
	defer c.Close()
	_ = c.SetDeadline(time.Now().Add(5 * time.Second))
	_, _ = c.Write([]byte("hello"))
	buf := make([]byte, 5)
	if _, err := io.ReadFull(c, buf); err != nil || string(buf) != "hello" {
		t.Fatalf("TCP echo: %v", err)
	}
}
