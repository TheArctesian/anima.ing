package localuser

import (
	"encoding/binary"
	"net/netip"
)

// The rows of the Windows TCP table that GetExtendedTcpTable gives with TCP_TABLE_OWNER_PID_CONNECTIONS: a count of
// 4 bytes, then MIB_TCPROW_OWNER_PID rows of 24 bytes for IPv4 or MIB_TCP6ROW_OWNER_PID rows of 56 bytes for IPv6.
// Windows keeps each number in little-endian order, and each address and port in network order.
const (
	tableRow4Size = 24
	tableRow6Size = 56
	// tableTimeWait is MIB_TCP_STATE_TIME_WAIT: a closed socket that waits for its last packets, with no owner.
	tableTimeWait = 11
)

// tableRows reads the rows of the table; the owner of each row is its process ID. A row in TIME_WAIT is left out.
func tableRows(table []byte, ipv6 bool) []connection {
	if len(table) < 4 {
		return nil
	}
	size := tableRow4Size
	if ipv6 {
		size = tableRow6Size
	}
	count := int(binary.LittleEndian.Uint32(table))
	var rows []connection
	for start := 4; count > 0 && start+size <= len(table); start += size {
		count--
		row, state := tableRow(table[start:start+size], ipv6)
		if state != tableTimeWait {
			rows = append(rows, row)
		}
	}
	return rows
}

// tableRow reads MIB_TCPROW_OWNER_PID (state, local address, local port, remote address, remote port, process
// ID) or MIB_TCP6ROW_OWNER_PID (local address, scope, local port, remote address, scope, remote port, state,
// process ID).
func tableRow(row []byte, ipv6 bool) (connection, uint32) {
	number := func(at int) uint32 { return binary.LittleEndian.Uint32(row[at:]) }
	if ipv6 {
		return connection{local: tableEnd(row[0:16], row[20:]), remote: tableEnd(row[24:40], row[44:]), owner: number(52)}, number(48)
	}
	return connection{local: tableEnd(row[4:8], row[8:]), remote: tableEnd(row[12:16], row[16:]), owner: number(20)}, number(0)
}

// tableEnd is an address and the port in the first two bytes of its 32-bit field, both in network order.
func tableEnd(address, port []byte) netip.AddrPort {
	addr, _ := netip.AddrFromSlice(address)
	return netip.AddrPortFrom(addr.Unmap(), binary.BigEndian.Uint16(port))
}
