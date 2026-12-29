// Package localuser tells whether a process of the OS user of this program holds the other end of a loopback TCP
// connection that this program accepted (TRL-037). Another user of the same computer can reach a loopback port,
// so the device link closes such a connection before it opens a stream to the hub.
package localuser

import (
	"errors"
	"net"
	"net/netip"
)

// ErrNotThisUser means that a process of a different OS user holds the other end of the connection, or that the
// system does not show its owner.
var ErrNotThisUser = errors.New("localuser: the connection does not come from a process of this user")

// connection is one row of the TCP table of the system: its two ends and the owner of the socket, a uid on Linux
// and a process ID on Windows.
type connection struct {
	local, remote netip.AddrPort
	owner         uint32
}

// Check returns nil when a process of the OS user of this program holds the other end of conn, a TCP connection
// that this program accepted. It returns ErrNotThisUser for each other connection. On Linux it reads the owner
// from /proc/net/tcp and /proc/net/tcp6, and on Windows from the TCP table and the token of the owner process.
// On each other system (macOS, iOS, Android) it accepts each TCP connection, as the link did before TRL-037.
func Check(conn net.Conn) error {
	peer, peerOK := endOf(conn.RemoteAddr())
	listener, listenerOK := endOf(conn.LocalAddr())
	if !peerOK || !listenerOK {
		return ErrNotThisUser
	}
	return ownedHere(peer, listener)
}

func endOf(addr net.Addr) (netip.AddrPort, bool) {
	tcp, ok := addr.(*net.TCPAddr)
	if !ok {
		return netip.AddrPort{}, false
	}
	end := tcp.AddrPort()
	return netip.AddrPortFrom(end.Addr().Unmap(), end.Port()), end.IsValid()
}

// ownersOf are the owners of the client ends of the connection from peer to listener: the rows whose local end
// is peer and whose remote end is listener.
func ownersOf(rows []connection, peer, listener netip.AddrPort) []uint32 {
	var owners []uint32
	for _, row := range rows {
		if row.local == peer && row.remote == listener {
			owners = append(owners, row.owner)
		}
	}
	return owners
}

// allOwn returns nil when there is at least one owner and own accepts each one.
func allOwn(owners []uint32, own func(owner uint32) bool) error {
	if len(owners) == 0 {
		return ErrNotThisUser
	}
	for _, owner := range owners {
		if !own(owner) {
			return ErrNotThisUser
		}
	}
	return nil
}
