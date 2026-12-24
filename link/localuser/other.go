//go:build (!linux && !windows) || android

package localuser

import "net/netip"

// ownedHere checks nothing: this system gives the link no fast, sure way to the owner of the socket of another
// process. macOS shows such a socket to its own user only through lsof, and Android lets no app read the TCP tables.
func ownedHere(netip.AddrPort, netip.AddrPort) error { return nil }
