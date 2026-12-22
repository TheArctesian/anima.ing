package wake

import (
	"net"
	"net/netip"
	"strings"
)

// Kind is what the system says an interface is.
type Kind int

// The kinds of interface.
const (
	// KindUnknown is an interface that the system does not describe: its flags and its name decide.
	KindUnknown Kind = iota
	// KindPhysical is a network card, wired or wireless.
	KindPhysical
	// KindVirtual is an interface with no card: a tunnel, a bridge, a veth, a Docker network, a loopback.
	KindVirtual
	// KindSwitch is a virtual adapter that carries the IPv4 default route, such as a Hyper-V external switch:
	// the local network of a card is behind it (Windows only).
	KindSwitch
)

// Interface is one network interface of this computer.
type Interface struct {
	Name  string
	Index int
	Flags net.Flags
	Kind  Kind
	// Addrs are the addresses of the interface with their networks.
	Addrs []netip.Prefix
}

// Target is one packet: its interface, the address that the socket takes on it, and where it goes.
type Target struct {
	Interface string
	Index     int
	Source    netip.Addr
	To        netip.Addr
	// Limited means that To is 255.255.255.255: the socket must name its interface, or the packet is not sent.
	Limited bool
}

// Limited is the broadcast address of the local network itself.
var Limited = netip.AddrFrom4([4]byte{255, 255, 255, 255})

// never are the networks of tunnels, of benchmarks and of link-local addresses: a packet never goes there.
var never = []netip.Prefix{
	netip.MustParsePrefix("100.64.0.0/10"),
	netip.MustParsePrefix("198.18.0.0/15"),
	netip.MustParsePrefix("169.254.0.0/16"),
	netip.MustParsePrefix("127.0.0.0/8"),
}

// virtualNames start the names of interfaces with no card, for a system that does not give the kind. The
// names of Windows are the friendly names of the adapters, such as "VirtualBox Host-Only Network".
var virtualNames = []string{
	"lo", "tun", "utun", "tap", "wg", "br", "bridge", "virbr", "veth", "docker", "vmnet", "vboxnet", "vethernet",
	"tailscale", "zt", "awdl", "llw", "ipsec", "ppp", "gif", "stf", "anpi",
	"virtualbox", "vmware", "zerotier", "openvpn",
}

// The IANA types of interface that can carry a local network: Ethernet and Wi-Fi (IEEE 802.11).
const (
	ifTypeEthernet = 6
	ifTypeWiFi     = 71
)

// adapter is what Windows says of an interface: the HardwareInterface flag and the Type of its row (MIB_IF_ROW2),
// and whether the IPv4 default route 0.0.0.0/0 goes out of it.
type adapter struct {
	hardware     bool
	ifType       uint32
	defaultRoute bool
}

// kind refuses each type but Ethernet and Wi-Fi, such as a tunnel or PPP. A card is physical. A virtual adapter
// is a switch when it carries the default route, such as a Hyper-V external switch, and virtual when it does not,
// such as a host-only or a TAP adapter.
func (a adapter) kind() Kind {
	switch {
	case a.ifType != ifTypeEthernet && a.ifType != ifTypeWiFi:
		return KindVirtual
	case a.hardware:
		return KindPhysical
	case a.defaultRoute:
		return KindSwitch
	default:
		return KindVirtual
	}
}

// usable reports whether a packet may go out of an interface.
func (i Interface) usable() bool {
	if i.Flags&net.FlagUp == 0 || i.Flags&net.FlagBroadcast == 0 || i.Flags&(net.FlagLoopback|net.FlagPointToPoint) != 0 {
		return false
	}
	switch i.Kind {
	case KindPhysical, KindSwitch:
		return true
	case KindVirtual:
		return false
	}
	name := strings.ToLower(i.Name)
	for _, prefix := range virtualNames {
		if strings.HasPrefix(name, prefix) {
			return false
		}
	}
	return true
}

// targets are the packets for the usable interfaces: one to the broadcast address of each IPv4 network, and one to
// 255.255.255.255 on each interface that has such a network.
func targets(interfaces []Interface) []Target {
	var targets []Target
	for _, iface := range interfaces {
		if !iface.usable() {
			continue
		}
		var source netip.Addr
		for _, network := range iface.Addrs {
			to, ok := broadcastOf(network)
			if !ok {
				continue
			}
			source = network.Addr()
			targets = append(targets, Target{Interface: iface.Name, Index: iface.Index, Source: source, To: to})
		}
		if source.IsValid() {
			targets = append(targets, Target{Interface: iface.Name, Index: iface.Index, Source: source, To: Limited, Limited: true})
		}
	}
	return targets
}

// broadcastOf is the broadcast address of an IPv4 network that a packet may reach.
func broadcastOf(network netip.Prefix) (netip.Addr, bool) {
	address := network.Addr()
	if !address.Is4() || network.Bits() < 8 || network.Bits() > 30 {
		return netip.Addr{}, false
	}
	octets := address.As4()
	value := uint32(octets[0])<<24 | uint32(octets[1])<<16 | uint32(octets[2])<<8 | uint32(octets[3])
	value |= ^uint32(0) >> network.Bits()
	to := netip.AddrFrom4([4]byte{byte(value >> 24), byte(value >> 16), byte(value >> 8), byte(value)})
	for _, refused := range never {
		if refused.Contains(address) || refused.Contains(to) {
			return netip.Addr{}, false
		}
	}
	return to, true
}
