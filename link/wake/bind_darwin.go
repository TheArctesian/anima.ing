package wake

import "golang.org/x/sys/unix"

// bindInterface names the interface of the socket (IP_BOUND_IF), which needs no privilege.
func bindInterface(fd uintptr, to Target) error {
	return unix.SetsockoptInt(int(fd), unix.IPPROTO_IP, unix.IP_BOUND_IF, to.Index)
}
