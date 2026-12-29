package localuser

import (
	"encoding/binary"
	"errors"
	"net"
	"net/netip"
	"slices"
	"testing"
)

// The device link listens on 127.0.0.1:41001 (A029) and a client of uid 1000 connects from port 52344 (CC78).
// A process of uid 1001 connects from port 52345 (CC79); a connection of before waits in TIME_WAIT on port 52346.
const procTCPFixture = `  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
   0: 0100007F:A029 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 35723077 1 0000000000000000 100 0 0 10 0
   1: 0100007F:CC78 0100007F:A029 01 00000000:00000000 00:00000000 00000000  1000        0 35723100 1 0000000000000000 20 4 30 10 -1
   2: 0100007F:A029 0100007F:CC78 01 00000000:00000000 00:00000000 00000000  1000        0 35723101 1 0000000000000000 20 4 30 10 -1
   3: 0100007F:CC79 0100007F:A029 01 00000000:00000000 00:00000000 00000000  1001        0 35723102 1 0000000000000000 20 4 30 10 -1
   4: 0100007F:CC7A 0100007F:A029 06 00000000:00000000 03:00000F9C 00000000     0        0 0 3 0000000000000000
`

// The same table for ::1 and for a client whose IPv6 socket reaches 127.0.0.1 by its mapped address.
const procTCP6Fixture = `  sl  local_address                         remote_address                        st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
   0: 00000000000000000000000001000000:A029 00000000000000000000000000000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 41 1 0000000000000000 100 0 0 10 0
   1: 00000000000000000000000001000000:CC78 00000000000000000000000001000000:A029 01 00000000:00000000 00:00000000 00000000  1000        0 42 1 0000000000000000 20 4 30 10 -1
   2: 0000000000000000FFFF00000100007F:CC7B 0000000000000000FFFF00000100007F:A029 01 00000000:00000000 00:00000000 00000000  1002        0 43 1 0000000000000000 20 4 30 10 -1
`

var (
	listener4 = netip.MustParseAddrPort("127.0.0.1:41001")
	listener6 = netip.MustParseAddrPort("[::1]:41001")
)

func ownerOf(rows []connection, peer string, listener netip.AddrPort) []uint32 {
	return ownersOf(rows, netip.MustParseAddrPort(peer), listener)
}

func TestTRL037TheProcTableGivesTheUidOfTheClientEnd(t *testing.T) {
	rows := procRows(procTCPFixture, binary.LittleEndian)
	if len(rows) != 4 {
		t.Fatalf("%d rows, want 4: the heading and the row in TIME_WAIT are left out (%v)", len(rows), rows)
	}
	for peer, want := range map[string][]uint32{
		"127.0.0.1:52344": {1000}, "127.0.0.1:52345": {1001}, "127.0.0.1:52346": nil, "127.0.0.1:41001": nil,
	} {
		if got := ownerOf(rows, peer, listener4); !slices.Equal(got, want) {
			t.Errorf("the owner of the client end %s is %v, want %v", peer, got, want)
		}
	}

	rows = procRows(procTCP6Fixture, binary.LittleEndian)
	if got := ownerOf(rows, "[::1]:52344", listener6); !slices.Equal(got, []uint32{1000}) {
		t.Errorf("the owner of the IPv6 client end is %v, want [1000]", got)
	}
	if got := ownerOf(rows, "127.0.0.1:52347", listener4); !slices.Equal(got, []uint32{1002}) {
		t.Errorf("the owner of a client end with a mapped address is %v, want [1002]", got)
	}
}

func TestTRL037TheProcTableIsReadInTheByteOrderOfTheMachine(t *testing.T) {
	bigEndian := "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid\n" +
		"   1: 7F000001:CC78 7F000001:A029 01 00000000:00000000 00:00000000 00000000  1000\n"
	if got := ownerOf(procRows(bigEndian, binary.BigEndian), "127.0.0.1:52344", listener4); !slices.Equal(got, []uint32{1000}) {
		t.Errorf("on a big-endian machine the owner is %v, want [1000]", got)
	}
	for _, line := range []string{
		"   1: 0100007F:CC78 0100007F:A029 01 00000000:00000000 00:00000000 00000000",
		"   1: 0100007G:CC78 0100007F:A029 01 00000000:00000000 00:00000000 00000000  1000",
		"   1: 0100007F:CC7 0100007F:A029 01 00000000:00000000 00:00000000 00000000  1000",
		"   1: 00007F:CC78 0100007F:A029 01 00000000:00000000 00:00000000 00000000  1000",
		"   1: 0100007F:CC78 0100007F:A029 01 00000000:00000000 00:00000000 00000000  -1",
	} {
		if rows := procRows(line, binary.LittleEndian); len(rows) != 0 {
			t.Errorf("the line %q gives %v, want no row", line, rows)
		}
	}
}

// tableOf is a Windows TCP table: the count, then the rows.
func tableOf(rows ...[]byte) []byte {
	table := binary.LittleEndian.AppendUint32(nil, uint32(len(rows)))
	for _, row := range rows {
		table = append(table, row...)
	}
	return table
}

// row4 is MIB_TCPROW_OWNER_PID; a port takes the first two bytes of its field, in network order.
func row4(state uint32, local, remote netip.AddrPort, pid uint32) []byte {
	row := binary.LittleEndian.AppendUint32(nil, state)
	for _, end := range []netip.AddrPort{local, remote} {
		address := end.Addr().As4()
		row = append(row, address[:]...)
		row = append(binary.BigEndian.AppendUint16(row, end.Port()), 0, 0)
	}
	return binary.LittleEndian.AppendUint32(row, pid)
}

// row6 is MIB_TCP6ROW_OWNER_PID.
func row6(state uint32, local, remote netip.AddrPort, pid uint32) []byte {
	var row []byte
	for _, end := range []netip.AddrPort{local, remote} {
		address := end.Addr().As16()
		row = append(row, address[:]...)
		row = binary.LittleEndian.AppendUint32(row, 0) // the scope
		row = append(binary.BigEndian.AppendUint16(row, end.Port()), 0, 0)
	}
	row = binary.LittleEndian.AppendUint32(row, state)
	return binary.LittleEndian.AppendUint32(row, pid)
}

func TestTRL037TheWindowsTableGivesTheProcessOfTheClientEnd(t *testing.T) {
	const established = 5
	client := netip.MustParseAddrPort("127.0.0.1:52344")
	table := tableOf(
		row4(established, client, listener4, 4242),
		row4(established, listener4, client, 777),
		row4(tableTimeWait, netip.MustParseAddrPort("127.0.0.1:52346"), listener4, 0),
	)
	rows := tableRows(table, false)
	if got := ownerOf(rows, "127.0.0.1:52344", listener4); !slices.Equal(got, []uint32{4242}) {
		t.Errorf("the process of the client end is %v, want [4242]", got)
	}
	if got := ownerOf(rows, "127.0.0.1:52346", listener4); got != nil {
		t.Errorf("a row in TIME_WAIT gives the owner %v, want none", got)
	}
	if got := tableRows(table[:len(table)-1], false); len(got) != 2 {
		t.Errorf("a table cut short gives %d rows, want the 2 whole rows", len(got))
	}

	mapped := netip.AddrPortFrom(netip.MustParseAddr("::ffff:127.0.0.1"), 52347)
	rows = tableRows(tableOf(
		row6(established, netip.MustParseAddrPort("[::1]:52344"), listener6, 31),
		row6(established, mapped, netip.AddrPortFrom(netip.MustParseAddr("::ffff:127.0.0.1"), 41001), 32),
	), true)
	if got := ownerOf(rows, "[::1]:52344", listener6); !slices.Equal(got, []uint32{31}) {
		t.Errorf("the process of the IPv6 client end is %v, want [31]", got)
	}
	if got := ownerOf(rows, "127.0.0.1:52347", listener4); !slices.Equal(got, []uint32{32}) {
		t.Errorf("the process of a client end with a mapped address is %v, want [32]", got)
	}
}

func TestTRL037AConnectionIsOwnOnlyWhenEachClientEndIsOwn(t *testing.T) {
	own := func(owner uint32) bool { return owner == 1000 }
	for _, row := range []struct {
		owners []uint32
		want   error
	}{
		{[]uint32{1000}, nil},
		{[]uint32{1001}, ErrNotThisUser},
		{[]uint32{1000, 1001}, ErrNotThisUser},
		{nil, ErrNotThisUser},
	} {
		if got := allOwn(row.owners, own); !errors.Is(got, row.want) || (row.want == nil && got != nil) {
			t.Errorf("owners %v: %v, want %v", row.owners, got, row.want)
		}
	}
}

// The same-user path on this system: a connection of this program to itself is its own, on IPv4 and on IPv6.
func TestTRL037AConnectionOfThisUserPasses(t *testing.T) {
	for _, address := range []string{"127.0.0.1:0", "[::1]:0"} {
		listener, err := net.Listen("tcp", address)
		if err != nil {
			t.Logf("no listener on %s: %v", address, err)
			continue
		}
		client, err := net.Dial("tcp", listener.Addr().String())
		if err != nil {
			t.Fatal(err)
		}
		accepted, err := listener.Accept()
		if err != nil {
			t.Fatal(err)
		}
		if err := Check(accepted); err != nil {
			t.Errorf("a connection of this user on %s: %v, want nil", address, err)
		}
		accepted.Close()
		client.Close()
		listener.Close()
	}

	near, far := net.Pipe()
	defer far.Close()
	defer near.Close()
	if err := Check(near); !errors.Is(err, ErrNotThisUser) {
		t.Errorf("a connection that is not TCP: %v, want ErrNotThisUser", err)
	}
}
