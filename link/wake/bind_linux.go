package wake

import "golang.org/x/sys/unix"

// bindInterface names the interface of the socket. Linux 5.7 and newer permit it with no privilege.
func bindInterface(fd uintptr, to Target) error { return unix.BindToDevice(int(fd), to.Interface) }
