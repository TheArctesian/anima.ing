//go:build linux

package wake

import (
	"net"
	"os"
	"path/filepath"
	"strings"

	"golang.org/x/sys/unix"
)

// netClass is where Linux describes each interface.
const netClass = "/sys/class/net"

func kindOf(iface net.Interface) Kind { return kindIn(netClass, iface.Name) }

// kindIn reads the kind from the description of the system: a card has the type Ethernet (ARPHRD_ETHER, also for
// Wi-Fi) and a device folder. A bridge, a veth, a Docker network or a WireGuard interface has no device folder, and
// a tunnel or a loopback has another type.
func kindIn(root, name string) Kind {
	if name == "" || strings.ContainsAny(name, "/\x00") || name == "." || name == ".." {
		return KindUnknown
	}
	folder := filepath.Join(root, name)
	kind, err := os.ReadFile(filepath.Join(folder, "type"))
	if err != nil {
		return KindUnknown
	}
	if strings.TrimSpace(string(kind)) != "1" {
		return KindVirtual
	}
	if _, err := os.Stat(filepath.Join(folder, "device")); err != nil {
		return KindVirtual
	}
	return KindPhysical
}

// bindInterface names the interface of the socket. Linux 5.7 and newer permit it with no privilege.
func bindInterface(fd uintptr, to Target) error { return unix.BindToDevice(int(fd), to.Interface) }
