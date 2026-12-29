package display_test

import (
	"bytes"
	"errors"
	"log/slog"
	"strings"
	"sync"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/display"
)

// fake counts the commands; its hold is held while released is false.
type fake struct {
	mu                 sync.Mutex
	wakes, holds, ends int
	wakeErr, holdErr   error
	woken              chan struct{}
}

func newFake() *fake { return &fake{woken: make(chan struct{}, 16)} }

func (f *fake) Wake() error {
	f.mu.Lock()
	f.wakes++
	f.mu.Unlock()
	f.woken <- struct{}{}
	return f.wakeErr
}

func (f *fake) Hold() (func(), error) {
	f.mu.Lock()
	defer f.mu.Unlock()
	if f.holdErr != nil {
		return nil, f.holdErr
	}
	f.holds++
	return func() {
		f.mu.Lock()
		defer f.mu.Unlock()
		f.ends++
	}, nil
}

func (f *fake) counts() (wakes, holds, ends int) {
	f.mu.Lock()
	defer f.mu.Unlock()
	return f.wakes, f.holds, f.ends
}

func (f *fake) waitForWakes(t *testing.T, n int) {
	t.Helper()
	for range n {
		select {
		case <-f.woken:
		case <-time.After(5 * time.Second):
			t.Fatal("the display was not woken in 5 s")
		}
	}
}

func discard() *slog.Logger { return slog.New(slog.DiscardHandler) }

// lockedLog is a log that the test reads while the package writes it.
type lockedLog struct {
	mu   sync.Mutex
	text bytes.Buffer
}

func (l *lockedLog) Write(p []byte) (int, error) {
	l.mu.Lock()
	defer l.mu.Unlock()
	return l.text.Write(p)
}

func (l *lockedLog) String() string {
	l.mu.Lock()
	defer l.mu.Unlock()
	return l.text.String()
}

func TestTRL003EachDisplaySessionWakesTheDisplayAndOneHoldLastsUntilTheLastCloses(t *testing.T) {
	commands := newFake()
	awake := display.New(commands, discard())
	vnc := awake.Keep(5900)
	rdp := awake.Keep(3389)
	commands.waitForWakes(t, 2)
	if wakes, holds, ends := commands.counts(); wakes != 2 || holds != 1 || ends != 0 {
		t.Fatalf("two sessions: %d wakes, %d holds, %d ends; want 2, 1, 0", wakes, holds, ends)
	}
	vnc()
	vnc() // a second release of one session changes nothing
	if _, _, ends := commands.counts(); ends != 0 {
		t.Fatal("the hold ended while a session is still open")
	}
	rdp()
	if _, holds, ends := commands.counts(); holds != 1 || ends != 1 {
		t.Fatalf("after the last session: %d holds, %d ends; want 1, 1", holds, ends)
	}
	again := awake.Keep(5900)
	commands.waitForWakes(t, 1)
	again()
	if _, holds, ends := commands.counts(); holds != 2 || ends != 2 {
		t.Fatalf("a new session after the end: %d holds, %d ends; want 2, 2", holds, ends)
	}
}

func TestTRL003APortWithNoDisplayKeepsNothingAwake(t *testing.T) {
	commands := newFake()
	awake := display.New(commands, discard())
	for _, port := range []uint16{22, 80, 443, 5901, 8443} {
		awake.Keep(port)()
	}
	if wakes, holds, _ := commands.counts(); wakes != 0 || holds != 0 {
		t.Fatalf("ports with no display: %d wakes, %d holds", wakes, holds)
	}
	display.New(nil, discard()).Keep(5900)() // a system with no commands
}

func TestTRL003AFailedWakeGoesToTheLogAndTheSessionGoesOn(t *testing.T) {
	var log lockedLog
	commands := newFake()
	commands.wakeErr = errors.New("hyprctl: no instance")
	commands.holdErr = errors.New("systemd-inhibit: not found")
	awake := display.New(commands, slog.New(slog.NewTextHandler(&log, nil)))
	release := awake.Keep(5900)
	commands.waitForWakes(t, 1)
	release()
	deadline := time.Now().Add(5 * time.Second)
	for !strings.Contains(log.String(), "hyprctl: no instance") && time.Now().Before(deadline) {
		time.Sleep(10 * time.Millisecond)
	}
	for _, want := range []string{"the display was not woken", "hyprctl: no instance", "is not kept awake", "systemd-inhibit: not found"} {
		if !strings.Contains(log.String(), want) {
			t.Errorf("the log has no %q:\n%s", want, log.String())
		}
	}
}
