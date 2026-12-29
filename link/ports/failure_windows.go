package ports

import (
	"errors"

	"golang.org/x/sys/windows"
)

func isRefused(err error) bool  { return errors.Is(err, windows.WSAECONNREFUSED) }
func isTimedOut(err error) bool { return errors.Is(err, windows.WSAETIMEDOUT) }
func isUnreachable(err error) bool {
	return errors.Is(err, windows.WSAENETUNREACH) || errors.Is(err, windows.WSAEHOSTUNREACH) || errors.Is(err, windows.WSAEADDRNOTAVAIL)
}
