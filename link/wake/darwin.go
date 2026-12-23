//go:build darwin

package wake

import (
	"net"

	"golang.org/x/sys/unix"
)

// kindOf is unknown: on macOS the flags and the name of an interface decide.
func kindOf(net.Interface) Kind { return KindUnknown }

// bindInterface names the interface of the socket (IP_BOUND_IF), which needs no privilege.
func bindInterface(fd uintptr, to Target) error {
	return unix.SetsockoptInt(int(fd), unix.IPPROTO_IP, unix.IP_BOUND_IF, to.Index)
}
