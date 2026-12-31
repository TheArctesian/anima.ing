//go:build linux && !android

package localuser

import (
	"encoding/binary"
	"errors"
	"fmt"
	"io/fs"
	"net/netip"
	"os"
)

// The TCP tables of Linux. Without IPv6 the second one is not there.
const (
	procTCP  = "/proc/net/tcp"
	procTCP6 = "/proc/net/tcp6"
)

// ownedHere compares the uid of the client end in the TCP tables with the uid of this program. A connection is in
// one table only: an IPv4 client end with a mapped address of an IPv6 socket is in the second one.
func ownedHere(peer, listener netip.AddrPort) error {
	uid := uint32(os.Getuid())
	for _, path := range []string{procTCP, procTCP6} {
		text, err := os.ReadFile(path)
		if path == procTCP6 && errors.Is(err, fs.ErrNotExist) {
			break
		}
		if err != nil {
			return fmt.Errorf("%w: %w", ErrNotThisUser, err)
		}
		if owners := ownersOf(procRows(string(text), binary.NativeEndian), peer, listener); len(owners) > 0 {
			return allOwn(owners, func(owner uint32) bool { return owner == uid })
		}
	}
	return ErrNotThisUser
}
