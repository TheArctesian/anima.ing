package sleep_test

import (
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/sleep"
)

var start = time.Date(2026, 12, 18, 9, 0, 0, 0, time.UTC)

func TestLNK017ALookOnTimeIsNoSleep(t *testing.T) {
	var watch sleep.Watch
	if watch.Slept(start, sleep.Every) {
		t.Fatal("the first look reports a sleep")
	}
	at := start
	for range 10 {
		// A busy computer runs a timer a little late; that is no sleep.
		at = at.Add(sleep.Every + sleep.Jump - time.Millisecond)
		if watch.Slept(at, sleep.Every) {
			t.Fatalf("a look %v after the one before reports a sleep", sleep.Every+sleep.Jump-time.Millisecond)
		}
	}
}

func TestLNK017AJumpOfTheWallClockIsASleep(t *testing.T) {
	for _, jump := range []time.Duration{time.Hour, sleep.Every + sleep.Jump + time.Millisecond, -sleep.Jump - time.Second} {
		var watch sleep.Watch
		watch.Slept(start, sleep.Every)
		if !watch.Slept(start.Add(jump), sleep.Every) {
			t.Errorf("a move of the wall clock by %v is not a sleep", jump)
		}
		if watch.Slept(start.Add(jump+sleep.Every), sleep.Every) {
			t.Errorf("the look after a sleep of %v reports a second sleep", jump)
		}
	}
}

func TestLNK017TheMonotonicClockDoesNotHideASleep(t *testing.T) {
	var watch sleep.Watch
	// time.Now carries a monotonic reading; a sleep moves only the wall clock.
	now := time.Now()
	watch.Slept(now, sleep.Every)
	woken := now.Add(sleep.Every).Round(0).Add(time.Hour)
	if !watch.Slept(woken, sleep.Every) {
		t.Fatal("a look an hour later by the wall clock is not a sleep")
	}
}
