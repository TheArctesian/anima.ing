package ports

import (
	"context"
	"errors"
	"io/fs"
	"net"
	"os"
	"slices"
	"sync"
	"time"
)

// The reasons of a failed connection to a local port. A reason is a fixed word: it never holds an address or
// the text of the error (LOG-007).
const (
	ReasonRefused      = "refused"
	ReasonTimeout      = "timeout"
	ReasonNotPermitted = "not_permitted"
	ReasonUnreachable  = "unreachable"
	ReasonOther        = "other"
)

// Reason classifies the error of a connection to a local port.
func Reason(err error) string {
	var timeout net.Error
	switch {
	case errors.Is(err, os.ErrDeadlineExceeded), errors.Is(err, context.DeadlineExceeded),
		errors.As(err, &timeout) && timeout.Timeout(), isTimedOut(err):
		return ReasonTimeout
	case isRefused(err), errors.Is(err, fs.ErrNotExist):
		return ReasonRefused
	case errors.Is(err, os.ErrPermission):
		return ReasonNotPermitted
	case isUnreachable(err):
		return ReasonUnreachable
	default:
		return ReasonOther
	}
}

// Failure is the last failed connection to one local port.
type Failure struct {
	Port   uint16    `json:"port"`
	Reason string    `json:"reason"`
	At     time.Time `json:"at"`
}

// Failures keeps the last failed connection of each local port while the device link runs. The zero value is empty.
type Failures struct {
	// Now is the clock. Nil means the system clock.
	Now  func() time.Time
	mu   sync.Mutex
	last map[uint16]Failure
}

// Record keeps the reason of a failed connection to port.
func (f *Failures) Record(port uint16, err error) {
	now := time.Now
	if f.Now != nil {
		now = f.Now
	}
	failure := Failure{Port: port, Reason: Reason(err), At: now().UTC()}
	f.mu.Lock()
	defer f.mu.Unlock()
	if f.last == nil {
		f.last = map[uint16]Failure{}
	}
	f.last[port] = failure
}

// Last gives the last failure of each port that failed, in the order of the ports.
func (f *Failures) Last() []Failure {
	f.mu.Lock()
	defer f.mu.Unlock()
	failures := make([]Failure, 0, len(f.last))
	for _, failure := range f.last {
		failures = append(failures, failure)
	}
	slices.SortFunc(failures, func(a, b Failure) int { return int(a.Port) - int(b.Port) })
	return failures
}
