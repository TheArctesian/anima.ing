package relaymove

import (
	"context"
	"log/slog"
	"sync"
	"time"

	"github.com/TheArctesian/anima/link/devices"
	"github.com/TheArctesian/anima/link/identity"
	"github.com/TheArctesian/anima/link/statedir"
	"github.com/TheArctesian/anima/link/tunnel"
)

// Mover applies the rules to the saved identity of one hub link, one change at a time, and logs each event.
type Mover struct {
	Dir     *statedir.Dir
	Devices *devices.Store
	Now     func() time.Time
	Log     *slog.Logger

	mu sync.Mutex
}

type rule func(hub identity.Hub, now time.Time) (identity.Hub, bool)

func (m *Mover) change(apply rule) error {
	m.mu.Lock()
	defer m.mu.Unlock()
	hub, err := identity.LoadHub(m.Dir)
	if err != nil {
		return err
	}
	next, changed := apply(hub, m.Now().UTC())
	if !changed {
		return nil
	}
	if err := next.Save(m.Dir); err != nil {
		return err
	}
	m.tell(hub.Move.Events, next.Move.Events)
	return nil
}

// tell logs the event that a rule added. A relay name is not a secret; a hub address is never in an event.
func (m *Mover) tell(before, after []identity.MoveEvent) {
	if len(after) == 0 {
		return
	}
	last := after[len(after)-1]
	if len(before) > 0 {
		if held := before[len(before)-1]; held.Step == last.Step && held.At.Equal(last.At) {
			return
		}
	}
	message := map[string]string{
		Started: "a relay move started", Ended: "the relay move ended",
		WentBack: "the hub went back to its relay of before", Cancelled: "the relay move was cancelled",
	}[last.Step]
	m.Log.Info(message, "from", last.From, "to", last.To)
}

// Given applies the relay that the link is given (HMD-079): at a first start it is the hub's relay, and
// later a different one starts a move.
func (m *Mover) Given(relay tunnel.Relay) error {
	return m.change(func(hub identity.Hub, now time.Time) (identity.Hub, bool) { return given(hub, relay, now) })
}

// Replace takes a relay by force; the devices cannot follow.
func (m *Mover) Replace(relay tunnel.Relay) error {
	return m.change(func(hub identity.Hub, now time.Time) (identity.Hub, bool) { return replaced(hub, relay, now) })
}

// Announce saves the relay that the operator announces.
func (m *Mover) Announce(next tunnel.Relay) error {
	return m.change(func(hub identity.Hub, now time.Time) (identity.Hub, bool) { return announced(hub, next, now) })
}

// Switch makes the announced relay the hub's relay now, and returns it. It returns identity.ErrNoNextRelay
// when none is announced.
func (m *Mover) Switch() (relay tunnel.Relay, err error) {
	var refusal error
	err = m.change(func(hub identity.Hub, now time.Time) (identity.Hub, bool) {
		next, none := switched(hub, now)
		relay, refusal = next.Relay, none
		return next, none == nil
	})
	if refusal != nil {
		return tunnel.Relay{}, refusal
	}
	return relay, err
}

// Landed notes that the hub link started.
func (m *Mover) Landed() error { return m.change(landed) }

// After says what a hub link does after a start that failed.
type After int

const (
	// GiveUp means that the failed start did not follow a move.
	GiveUp After = iota
	// Retry means that the hub stays on the new relay and tries again.
	Retry
	// Back means that the hub is on its relay of before.
	Back
)

// StartFailed counts a start that the relay failed (HMD-081).
func (m *Mover) StartFailed() (after After, err error) {
	err = m.change(func(hub identity.Hub, now time.Time) (identity.Hub, bool) {
		next, counted := failed(hub, now)
		switch {
		case !counted:
		case next.Move.Before.IsZero():
			after = Back
		default:
			after = Retry
		}
		return next, counted
	})
	return after, err
}

// Check switches the relay when the move is due and reports that it did; the link must then start again.
// It also forgets the relay of before once a device is on the new one.
func (m *Mover) Check() (moved bool, err error) {
	list := m.Devices.All()
	err = m.change(func(hub identity.Hub, now time.Time) (identity.Hub, bool) {
		hub, confirmed := answered(hub, list)
		if !due(hub, list, now) {
			return hub, confirmed
		}
		next, none := switched(hub, now)
		if none != nil {
			return hub, confirmed
		}
		moved = true
		return next, true
	})
	return moved && err == nil, err
}

// Watch calls Check once each interval until ctx ends. After a switch it calls moved and returns.
func (m *Mover) Watch(ctx context.Context, every time.Duration, moved func()) {
	ticker := time.NewTicker(every)
	defer ticker.Stop()
	for {
		select {
		case <-ctx.Done():
			return
		case <-ticker.C:
		}
		switched, err := m.Check()
		if err != nil {
			m.Log.Warn("the relay move could not be checked", "cause", err)
		}
		if switched {
			moved()
			return
		}
	}
}
