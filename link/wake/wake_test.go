package wake_test

import (
	"bytes"
	"errors"
	"net"
	"net/netip"
	"slices"
	"testing"

	"github.com/TheArctesian/anima/link/wake"
)

func TestTRL004AMACIsSixLowerCaseHexPairs(t *testing.T) {
	mac, ok := wake.ParseMAC("00:1a:2b:3c:4d:5e")
	if !ok || mac != (wake.MAC{0x00, 0x1a, 0x2b, 0x3c, 0x4d, 0x5e}) || mac.String() != "00:1a:2b:3c:4d:5e" {
		t.Fatalf("ParseMAC = %v, %v", mac, ok)
	}
	for _, bad := range []string{
		"", "00:1A:2B:3C:4D:5E", "00-1a-2b-3c-4d-5e", "001a.2b3c.4d5e", "00:1a:2b:3c:4d", "00:1a:2b:3c:4d:5e:6f",
		"00:1a:2b:3c:4d:5g", "0:1a:2b:3c:4d:5e:", " 00:1a:2b:3c:4d:5", "00:1a:2b:3c:4d:5e\n",
	} {
		if _, ok := wake.ParseMAC(bad); ok {
			t.Errorf("ParseMAC(%q) is valid", bad)
		}
	}
}

func TestTRL004TheMagicPacketIsSixFFThenTheMACSixteenTimes(t *testing.T) {
	mac := wake.MAC{1, 2, 3, 4, 5, 6}
	packet := mac.Packet()
	if len(packet) != 102 || !bytes.Equal(packet[:6], bytes.Repeat([]byte{0xff}, 6)) {
		t.Fatalf("the packet has %d bytes and starts %x", len(packet), packet[:6])
	}
	if !bytes.Equal(packet[6:], bytes.Repeat(mac[:], 16)) {
		t.Fatalf("the packet after its start is %x", packet[6:])
	}
}

const card = net.FlagUp | net.FlagBroadcast | net.FlagMulticast | net.FlagRunning

func networks(texts ...string) []netip.Prefix {
	var prefixes []netip.Prefix
	for _, text := range texts {
		prefixes = append(prefixes, netip.MustParsePrefix(text))
	}
	return prefixes
}

func sentTo(interfaces []wake.Interface) []string {
	sender := &fakeSender{}
	wake.SendTo(wake.MAC{1, 2, 3, 4, 5, 6}, interfaces, sender)
	var to []string
	for _, target := range sender.sent {
		to = append(to, target.Interface+" "+target.Source.String()+">"+target.To.String())
	}
	return to
}

func TestTRL004ThePacketGoesToTheBroadcastAddressOfEachPhysicalIPv4Network(t *testing.T) {
	got := sentTo([]wake.Interface{
		{Name: "en0", Index: 4, Flags: card, Addrs: networks("192.168.1.20/24", "fe80::1/64", "10.1.0.7/16")},
		{Name: "eth1", Index: 5, Flags: card, Kind: wake.KindPhysical, Addrs: networks("172.16.5.9/22")},
	})
	want := []string{
		"en0 192.168.1.20>192.168.1.255", "en0 10.1.0.7>10.1.255.255", "en0 10.1.0.7>255.255.255.255",
		"eth1 172.16.5.9>172.16.7.255", "eth1 172.16.5.9>255.255.255.255",
	}
	if !slices.Equal(got, want) {
		t.Fatalf("the packets go to\n%q\nwant\n%q", got, want)
	}
}

func TestTRL004NoPacketGoesThroughATunnelABridgeOrALinkLocalInterface(t *testing.T) {
	refused := []wake.Interface{
		{Name: "lo", Flags: net.FlagUp | net.FlagLoopback, Addrs: networks("127.0.0.1/8")},
		{Name: "utun3", Flags: net.FlagUp | net.FlagPointToPoint, Addrs: networks("100.101.1.2/32")},
		{Name: "tun0", Flags: net.FlagUp | net.FlagPointToPoint | net.FlagMulticast, Addrs: networks("10.8.0.2/24")},
		{Name: "wg0", Flags: card, Addrs: networks("10.9.0.2/24")},
		{Name: "tap0", Flags: card, Addrs: networks("10.10.0.2/24")},
		{Name: "docker0", Flags: card, Addrs: networks("172.17.0.1/16")},
		{Name: "br-5c1f", Flags: card, Addrs: networks("172.18.0.1/16")},
		{Name: "bridge0", Flags: card, Addrs: networks("192.168.2.1/24")},
		{Name: "veth12ab", Flags: card, Addrs: networks("10.11.0.1/24")},
		{Name: "vEthernet (WSL)", Flags: card, Addrs: networks("172.20.0.1/20")},
		{Name: "Tailscale", Flags: card, Addrs: networks("100.70.0.5/10")},
		// The friendly names of Windows adapters, when Windows does not say what the adapter is (TRL-036).
		{Name: "VirtualBox Host-Only Network", Flags: card, Addrs: networks("192.168.56.1/24")},
		{Name: "VMware Network Adapter VMnet8", Flags: card, Addrs: networks("192.168.80.1/24")},
		{Name: "ZeroTier One [8056c2e21c000001]", Flags: card, Addrs: networks("10.147.17.5/24")},
		{Name: "OpenVPN TAP-Windows6", Flags: card, Addrs: networks("10.8.1.6/24")},
		// A Hyper-V external switch carries the local network, but by its name alone it is a virtual adapter.
		{Name: "vEthernet (External)", Flags: card, Addrs: networks("192.168.1.30/24")},
		// The system says it has no card, whatever its name.
		{Name: "lan0", Flags: card, Kind: wake.KindVirtual, Addrs: networks("192.168.3.1/24")},
		{Name: "en5", Flags: net.FlagBroadcast, Addrs: networks("192.168.4.2/24")}, // down
		{Name: "en6", Flags: net.FlagUp, Addrs: networks("192.168.5.2/24")},        // no broadcast
		{Name: "en7", Flags: card, Addrs: networks("169.254.10.2/16", "100.64.3.4/10", "198.18.0.9/15", "192.168.6.2/31")},
		{Name: "en8", Flags: card, Addrs: networks("fd00::5/64")},
	}
	if got := sentTo(refused); len(got) != 0 {
		t.Fatalf("packets go to %q", got)
	}
}

type fakeSender struct {
	sent    []wake.Target
	failing map[netip.Addr]bool
}

var errSend = errors.New("the network is unreachable")

func (f *fakeSender) Send(packet []byte, to wake.Target) error {
	if len(packet) != 102 {
		return errors.New("not a magic packet")
	}
	if f.failing[to.To] {
		return errSend
	}
	f.sent = append(f.sent, to)
	return nil
}

func TestTRL004SendToCountsThePacketsThatWentOut(t *testing.T) {
	interfaces := []wake.Interface{{Name: "en0", Flags: card, Addrs: networks("192.168.1.20/24")}}
	sender := &fakeSender{failing: map[netip.Addr]bool{wake.Limited: true}}
	if sent := wake.SendTo(wake.MAC{1, 2, 3, 4, 5, 6}, interfaces, sender); sent != 1 || len(sender.sent) != 1 {
		t.Fatalf("%d packets went out (%v), want 1: the limited broadcast failed", sent, sender.sent)
	}
	everything := &fakeSender{failing: map[netip.Addr]bool{wake.Limited: true, netip.MustParseAddr("192.168.1.255"): true}}
	if sent := wake.SendTo(wake.MAC{1, 2, 3, 4, 5, 6}, interfaces, everything); sent != 0 {
		t.Fatalf("%d packets went out, want none", sent)
	}
	if sent := wake.SendTo(wake.MAC{1, 2, 3, 4, 5, 6}, nil, &fakeSender{}); sent != 0 {
		t.Fatalf("with no interface %d packets went out", sent)
	}
}
