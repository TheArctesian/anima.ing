// Package display wakes the display of this computer when a remote display session opens, and keeps the computer
// and its display awake until the last such session closes (TRL-003; on Windows TRL-040).
//
// A failed command goes to the log and never stops the session.
package display

import (
	"log/slog"
	"sync"
)

// Shown reports whether a local port carries a remote display: VNC (5900) or RDP (3389, also the bundled RDP host).
func Shown(port uint16) bool { return port == 5900 || port == 3389 }

// Commands are the fixed commands of one system.
type Commands interface {
	// Wake turns the display on now.
	Wake() error
	// Hold keeps the computer and the display awake until release is called.
	Hold() (release func(), err error)
}

// Awake counts the open display sessions. Use New.
type Awake struct {
	commands Commands
	log      *slog.Logger

	mu      sync.Mutex
	open    int
	release func()
}

// New keeps the display awake with commands, and logs a command that fails to log. Nil commands keep nothing awake.
func New(commands Commands, log *slog.Logger) *Awake {
	return &Awake{commands: commands, log: log}
}

// Keep wakes the display for a session on port and keeps it awake until each returned release of an open session is
// called. A port that carries no display changes nothing.
func (a *Awake) Keep(port uint16) (release func()) {
	if a.commands == nil || !Shown(port) {
		return func() {}
	}
	go a.wake()
	a.mu.Lock()
	defer a.mu.Unlock()
	a.open++
	if a.open == 1 {
		held, err := a.commands.Hold()
		if err != nil {
			a.log.Warn("the computer is not kept awake for the remote display session", "cause", err)
		}
		a.release = held
	}
	return sync.OnceFunc(a.end)
}

func (a *Awake) wake() {
	if err := a.commands.Wake(); err != nil {
		a.log.Warn("the display was not woken for the remote display session", "cause", err)
	}
}

func (a *Awake) end() {
	a.mu.Lock()
	defer a.mu.Unlock()
	a.open--
	if a.open == 0 && a.release != nil {
		a.release()
		a.release = nil
	}
}
