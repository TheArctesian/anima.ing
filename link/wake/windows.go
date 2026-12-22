//go:build windows

package wake

import (
	"errors"
	"net"
	"syscall"
	"unsafe"

	"golang.org/x/sys/windows"
)

var errNoBind = errors.New("wake: this system does not name the interface of a socket")

// hardwareInterface is the first bit of InterfaceAndOperStatusFlags in MIB_IF_ROW2.
const hardwareInterface = 1

// getIfEntry2 is in each Windows that Go supports; GetIfEntry2Ex is not in the first versions of Windows 10.
var getIfEntry2 = windows.NewLazySystemDLL("iphlpapi.dll").NewProc("GetIfEntry2")

// kindOf asks Windows for the row of the interface and for its IPv4 default route. The name of a Windows interface
// is the friendly name of its adapter, which a person or a program chooses. When Windows does not answer, the
// kind is unknown and the name decides.
func kindOf(iface net.Interface) Kind {
	row, err := rowOf(iface.Index)
	if err != nil {
		return KindUnknown
	}
	route, err := carriesDefaultRoute(row.InterfaceIndex)
	if err != nil {
		return KindUnknown
	}
	return adapter{hardware: row.InterfaceAndOperStatusFlags&hardwareInterface != 0, ifType: row.Type, defaultRoute: route}.kind()
}

// rowOf is the row of the interface table (MIB_IF_ROW2) for the interface index.
func rowOf(index int) (windows.MibIfRow2, error) {
	row := windows.MibIfRow2{InterfaceIndex: uint32(index)}
	if err := getIfEntry2.Find(); err != nil {
		return row, err
	}
	status, _, _ := getIfEntry2.Call(uintptr(unsafe.Pointer(&row)))
	if status != 0 {
		return row, syscall.Errno(status)
	}
	return row, nil
}

// carriesDefaultRoute reports whether the IPv4 route 0.0.0.0/0 goes out of the interface.
func carriesDefaultRoute(index uint32) (bool, error) {
	var table *windows.MibIpForwardTable2
	if err := windows.GetIpForwardTable2(windows.AF_INET, &table); err != nil {
		return false, err
	}
	defer windows.FreeMibTable(unsafe.Pointer(table))
	for _, route := range table.Rows() {
		if route.InterfaceIndex == index && route.DestinationPrefix.PrefixLength == 0 {
			return true, nil
		}
	}
	return false, nil
}

// bindInterface is refused: with no named interface the limited broadcast could leave through any interface.
func bindInterface(uintptr, Target) error { return errNoBind }

func allowBroadcast(fd uintptr) error {
	return syscall.SetsockoptInt(syscall.Handle(fd), syscall.SOL_SOCKET, syscall.SO_BROADCAST, 1)
}
