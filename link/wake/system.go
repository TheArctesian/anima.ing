package wake

import (
	"net"
	"net/netip"
)

// System reads the interfaces of this computer, each with its kind where the system gives it.
func System() ([]Interface, error) {
	found, err := net.Interfaces()
	if err != nil {
		return nil, err
	}
	interfaces := make([]Interface, 0, len(found))
	for _, iface := range found {
		addrs, err := iface.Addrs()
		if err != nil {
			continue
		}
		described := Interface{Name: iface.Name, Index: iface.Index, Flags: iface.Flags, Kind: kindOf(iface.Name)}
		for _, addr := range addrs {
			if network, ok := addr.(*net.IPNet); ok {
				if prefix, ok := prefixOf(network); ok {
					described.Addrs = append(described.Addrs, prefix)
				}
			}
		}
		interfaces = append(interfaces, described)
	}
	return interfaces, nil
}

func prefixOf(network *net.IPNet) (netip.Prefix, bool) {
	address, ok := netip.AddrFromSlice(network.IP)
	if !ok {
		return netip.Prefix{}, false
	}
	bits, size := network.Mask.Size()
	if address.Is4In6() && size == 128 {
		bits -= 96
	}
	prefix := netip.PrefixFrom(address.Unmap(), bits)
	return prefix, prefix.IsValid()
}
