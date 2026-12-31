//go:build unix

package ports

import (
	"errors"
	"syscall"
)

func isRefused(err error) bool  { return errors.Is(err, syscall.ECONNREFUSED) }
func isTimedOut(err error) bool { return errors.Is(err, syscall.ETIMEDOUT) }
func isUnreachable(err error) bool {
	return errors.Is(err, syscall.ENETUNREACH) || errors.Is(err, syscall.EHOSTUNREACH) || errors.Is(err, syscall.EADDRNOTAVAIL)
}
