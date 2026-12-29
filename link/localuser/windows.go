//go:build windows

package localuser

import (
	"fmt"
	"net/netip"
	"os"
	"syscall"
	"unsafe"

	"golang.org/x/sys/windows"
)

// tcpTableOwnerPIDConnections is TCP_TABLE_OWNER_PID_CONNECTIONS: each connection that is not listening, with the
// process ID of its owner.
const tcpTableOwnerPIDConnections = 4

var getExtendedTCPTable = windows.NewLazySystemDLL("iphlpapi.dll").NewProc("GetExtendedTcpTable")

// ownedHere finds the process of the client end in the TCP tables and compares the user of its token with the
// user of this program.
func ownedHere(peer, listener netip.AddrPort) error {
	own, err := windows.GetCurrentProcessToken().GetTokenUser()
	if err != nil {
		return fmt.Errorf("%w: %w", ErrNotThisUser, err)
	}
	var rows []connection
	for _, family := range []uint32{windows.AF_INET, windows.AF_INET6} {
		table, err := tcpTable(family)
		if err != nil {
			return fmt.Errorf("%w: %w", ErrNotThisUser, err)
		}
		rows = append(rows, tableRows(table, family == windows.AF_INET6)...)
	}
	self := uint32(os.Getpid())
	return allOwn(ownersOf(rows, peer, listener), func(pid uint32) bool {
		return pid == self || runsAs(pid, own.User.Sid)
	})
}

// tcpTable asks for the table of one address family; a table that grows between two calls gets a new try.
func tcpTable(family uint32) ([]byte, error) {
	if err := getExtendedTCPTable.Find(); err != nil {
		return nil, err
	}
	size := uint32(16 * 1024)
	for range 4 {
		table := make([]byte, size)
		status, _, _ := getExtendedTCPTable.Call(uintptr(unsafe.Pointer(&table[0])), uintptr(unsafe.Pointer(&size)),
			0, uintptr(family), tcpTableOwnerPIDConnections, 0)
		switch syscall.Errno(status) {
		case windows.ERROR_SUCCESS:
			return table, nil
		case windows.ERROR_INSUFFICIENT_BUFFER:
			size += 4 * 1024
		default:
			return nil, syscall.Errno(status)
		}
	}
	return nil, windows.ERROR_INSUFFICIENT_BUFFER
}

// runsAs reports whether the process runs as the user sid. A process that this user cannot open is not its own.
func runsAs(pid uint32, sid *windows.SID) bool {
	process, err := windows.OpenProcess(windows.PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
	if err != nil {
		return false
	}
	defer windows.CloseHandle(process)
	var token windows.Token
	if err := windows.OpenProcessToken(process, windows.TOKEN_QUERY, &token); err != nil {
		return false
	}
	defer token.Close()
	user, err := token.GetTokenUser()
	return err == nil && user.User.Sid.Equals(sid)
}
