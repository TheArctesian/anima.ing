// Package sleep sees that this computer slept: its wall clock moved much more than the time between two looks (LNK-017).
//
// A sleeping process runs no timer, so the next look comes late by the wall clock. The look compares the wall
// clock only (without the monotonic reading), because on some systems the monotonic clock also stops in a sleep.
package sleep

import "time"

const (
	// Every is the time between two looks of a running device link.
	Every = 2 * time.Second
	// Jump is how much later than Every a look must come, or how far the clock must go back, to count as a sleep.
	Jump = 5 * time.Second
)

// Watch compares each look at the wall clock with the one before it. The zero value has no look yet.
type Watch struct {
	last time.Time
}

// Slept records a look at now and reports whether the wall clock jumped since the last look:
// more than every and Jump forward, or more than Jump back. The first look reports false.
func (w *Watch) Slept(now time.Time, every time.Duration) bool {
	now = now.Round(0)
	last := w.last
	w.last = now
	if last.IsZero() {
		return false
	}
	moved := now.Sub(last)
	return moved > every+Jump || moved < -Jump
}
