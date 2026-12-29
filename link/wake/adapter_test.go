package wake

import (
	"net"
	"testing"
)

// up is an interface that is up and has a broadcast address.
const up = net.FlagUp | net.FlagBroadcast | net.FlagMulticast | net.FlagRunning

// The decision of TRL-036 for a Windows interface, on every system: what Windows says of the adapter, and the
// name when Windows does not answer.
func TestTRL036WindowsSaysWhetherAnAdapterCarriesTheLocalNetwork(t *testing.T) {
	const ppp, tunnel, wintun, mobile = 23, 131, 53, 243
	for _, row := range []struct {
		name   string
		answer *adapter
		flags  net.Flags
		want   bool
	}{
		{"Ethernet", &adapter{hardware: true, ifType: ifTypeEthernet}, up, true},
		{"Wi-Fi", &adapter{hardware: true, ifType: ifTypeWiFi, defaultRoute: true}, up, true},
		{"Local Area Connection", &adapter{hardware: true, ifType: ifTypeEthernet}, up, true},
		{"vEthernet (External)", &adapter{ifType: ifTypeEthernet, defaultRoute: true}, up, true},
		{"vEthernet (Default Switch)", &adapter{ifType: ifTypeEthernet}, up, false},
		{"VirtualBox Host-Only Network", &adapter{ifType: ifTypeEthernet}, up, false},
		{"VMware Network Adapter VMnet8", &adapter{ifType: ifTypeEthernet}, up, false},
		{"OpenVPN TAP-Windows6", &adapter{ifType: ifTypeEthernet}, up, false},
		{"ZeroTier One [8056c2e21c000001]", &adapter{ifType: ifTypeEthernet}, up, false},
		{"Ethernet 3", &adapter{ifType: ifTypeEthernet}, up, false},
		{"Cellular", &adapter{hardware: true, ifType: mobile, defaultRoute: true}, up, false},
		{"Dial-up", &adapter{hardware: true, ifType: ppp, defaultRoute: true}, up, false},
		{"Teredo", &adapter{ifType: tunnel, defaultRoute: true}, up, false},
		{"WireGuard home", &adapter{ifType: wintun, defaultRoute: true}, up, false},
		// The flags still refuse a card that is down or has no broadcast.
		{"Ethernet 2", &adapter{hardware: true, ifType: ifTypeEthernet}, net.FlagBroadcast, false},
		{"Wi-Fi 2", &adapter{hardware: true, ifType: ifTypeWiFi}, net.FlagUp, false},
		// Windows does not answer: the name decides, and its refusals apply.
		{"Ethernet", nil, up, true},
		{"vEthernet (External)", nil, up, false},
		{"VirtualBox Host-Only Network", nil, up, false},
	} {
		kind := KindUnknown
		if row.answer != nil {
			kind = row.answer.kind()
		}
		iface := Interface{Name: row.name, Flags: row.flags, Kind: kind}
		if got := iface.usable(); got != row.want {
			t.Errorf("%q with the answer %+v: usable %v, want %v", row.name, row.answer, got, row.want)
		}
	}
}
