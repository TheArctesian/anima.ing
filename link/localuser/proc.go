package localuser

import (
	"encoding/binary"
	"encoding/hex"
	"net/netip"
	"strconv"
	"strings"
)

// procTimeWait is the state of a closed socket that waits for its last packets: it has no owner.
const procTimeWait = "06"

// procRows reads the rows of /proc/net/tcp or /proc/net/tcp6. Each field of a row is separated by spaces: the
// number of the row, the local end, the remote end, the state, four counters and the uid of the owner. The
// kernel prints each 32-bit word of an address as a hex number in the byte order of the machine, given as order,
// and the port as a hex number. A row that cannot be read, such as the heading, and a row in TIME_WAIT are left out.
func procRows(text string, order binary.ByteOrder) []connection {
	var rows []connection
	for _, line := range strings.Split(text, "\n") {
		fields := strings.Fields(line)
		if len(fields) < 8 || fields[3] == procTimeWait {
			continue
		}
		local, localOK := procEnd(fields[1], order)
		remote, remoteOK := procEnd(fields[2], order)
		uid, err := strconv.ParseUint(fields[7], 10, 32)
		if localOK && remoteOK && err == nil {
			rows = append(rows, connection{local: local, remote: remote, owner: uint32(uid)})
		}
	}
	return rows
}

// procEnd reads an end like 0100007F:A029: the address in 8 or 32 hex digits, a colon, and the port in 4.
func procEnd(text string, order binary.ByteOrder) (end netip.AddrPort, ok bool) {
	hexAddress, hexPort, found := strings.Cut(text, ":")
	printed, err := hex.DecodeString(hexAddress)
	if !found || err != nil || (len(printed) != 4 && len(printed) != 16) || len(hexPort) != 4 {
		return netip.AddrPort{}, false
	}
	port, err := strconv.ParseUint(hexPort, 16, 16)
	if err != nil {
		return netip.AddrPort{}, false
	}
	// Each printed word is a number: put it back in memory in the byte order of the machine.
	octets := make([]byte, len(printed))
	for i := 0; i < len(printed); i += 4 {
		order.PutUint32(octets[i:], binary.BigEndian.Uint32(printed[i:]))
	}
	address, _ := netip.AddrFromSlice(octets)
	return netip.AddrPortFrom(address.Unmap(), uint16(port)), true
}
