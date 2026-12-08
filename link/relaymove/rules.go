// Package relaymove moves a hub by itself to the relay that its link is given (HMD-079 to HMD-081).
package relaymove

import (
	"slices"
	"time"

	"github.com/TheArctesian/anima/link/devices"
	"github.com/TheArctesian/anima/link/identity"
	"github.com/TheArctesian/anima/link/tunnel"
)

const (
	// AnnouncePeriod is the longest time that a move waits for devices to read the notice (HMD-080).
	AnnouncePeriod = 7 * 24 * time.Hour
	// recent is how long after its last connection a move still waits for a device (HMD-080).
	recent = 30 * 24 * time.Hour
	// The hub goes back when its start on the new relay fails this many times within failureWindow (HMD-081).
	failures      = 3
	failureWindow = 10 * time.Minute
	keptEvents    = 16
)

// The steps of a move, each written as an event (HMD-079).
const (
	Started   = "started"
	Ended     = "ended"
	WentBack  = "went_back"
	Cancelled = "cancelled"
)

// record adds one event and keeps the last ones.
func record(hub identity.Hub, event identity.MoveEvent) identity.Hub {
	events := append(slices.Clone(hub.Move.Events), event)
	hub.Move.Events = events[max(0, len(events)-keptEvents):]
	return hub
}

// Each rule takes the saved identity and returns it with a report of whether it changed.

// given applies the relay that the link was given at a start (HMD-079).
func given(hub identity.Hub, relay tunnel.Relay, now time.Time) (identity.Hub, bool) {
	waiting := !hub.Move.Announced.IsZero()
	switch {
	case hub.Relay.IsZero():
		hub.Relay = relay
	case relay.SameAs(hub.Relay):
		return cancelled(hub, now)
	case waiting && relay.SameAs(hub.NextRelay), refusedLately(hub.Move, relay, now):
		return hub, false
	default:
		hub.NextRelay, hub.Move.Announced = relay, now
		hub = record(hub, identity.MoveEvent{At: now, Step: Started, From: hub.Relay.Name(), To: relay.Name()})
	}
	return hub, true
}

// refusedLately reports a relay that the hub went back from; it is not tried again for one announce period.
func refusedLately(move identity.Move, relay tunnel.Relay, now time.Time) bool {
	return relay.SameAs(move.Refused) && now.Sub(move.RefusedAt) < AnnouncePeriod
}

// cancelled ends a move that waits, and leaves the operator's own announcement as it is.
func cancelled(hub identity.Hub, now time.Time) (identity.Hub, bool) {
	if hub.Move.Announced.IsZero() {
		return hub, false
	}
	target := hub.NextRelay.Name()
	hub.NextRelay, hub.Move.Announced = tunnel.Relay{}, time.Time{}
	return record(hub, identity.MoveEvent{At: now, Step: Cancelled, From: hub.Relay.Name(), To: target}), true
}

// replaced takes a relay by force: no move, and no way back (-replace-relay).
func replaced(hub identity.Hub, relay tunnel.Relay, now time.Time) (identity.Hub, bool) {
	hub, _ = cancelled(hub, now)
	hub.Relay, hub.NextRelay = relay, tunnel.Relay{}
	hub.Move = identity.Move{Events: hub.Move.Events}
	return hub, true
}

// announced is the operator's relay.announce: the hub does not switch by itself to this relay.
// An announcement of the relay of a waiting move leaves that move as it is.
func announced(hub identity.Hub, next tunnel.Relay, now time.Time) (identity.Hub, bool) {
	if !hub.Move.Announced.IsZero() && next.SameAs(hub.NextRelay) {
		return hub, false
	}
	hub, _ = cancelled(hub, now)
	hub.NextRelay = next
	return hub, true
}

// switched makes the announced relay the relay of the hub. A move that the hub made by itself keeps the relay
// of before for the way back (HMD-081); the operator's relay.switch of an own announcement has none, as before.
func switched(hub identity.Hub, now time.Time) (identity.Hub, error) {
	next, err := hub.Switched()
	if err != nil {
		return identity.Hub{}, err
	}
	next.Move = identity.Move{Events: hub.Move.Events}
	if hub.Move.Announced.IsZero() {
		return next, nil
	}
	next.Move.Switched, next.Move.Before = now, hub.Relay
	// With a switch before this one that no device followed, the devices are still on the older relay.
	if older := hub.Move.Before; !older.IsZero() && !older.SameAs(next.Relay) {
		next.Move.Before = older
	}
	return next, nil
}

// landed notes the first start of the link on the new relay: the move ended.
func landed(hub identity.Hub, now time.Time) (identity.Hub, bool) {
	if hub.Move.Before.IsZero() || hub.Move.Landed {
		return hub, false
	}
	hub.Move.Landed = true
	return record(hub, identity.MoveEvent{At: now, Step: Ended, From: hub.Move.Before.Name(), To: hub.Relay.Name()}), true
}

// failed counts a start that failed on a new relay, and goes back to the relay of before at the third (HMD-081).
func failed(hub identity.Hub, now time.Time) (identity.Hub, bool) {
	before := hub.Move.Before
	if before.IsZero() {
		return hub, false
	}
	late := func(at time.Time) bool { return now.Sub(at) >= failureWindow }
	hub.Move.Failed = append(slices.DeleteFunc(slices.Clone(hub.Move.Failed), late), now)
	if len(hub.Move.Failed) < failures {
		return hub, true
	}
	bad := hub.Relay
	hub.Relay, hub.NextRelay = before, tunnel.Relay{}
	hub.Move = identity.Move{Events: hub.Move.Events, Refused: bad, RefusedAt: now}
	return record(hub, identity.MoveEvent{At: now, Step: WentBack, From: bad.Name(), To: before.Name()}), true
}

// answered forgets the relay of before once a device has connected on the new relay (HMD-081).
func answered(hub identity.Hub, list []devices.Device) (identity.Hub, bool) {
	since := hub.Move.Switched
	onNew := func(device devices.Device) bool { return !device.Connected.Before(since) }
	if hub.Move.Before.IsZero() || !slices.ContainsFunc(list, onNew) {
		return hub, false
	}
	hub.Move.Switched, hub.Move.Before, hub.Move.Failed, hub.Move.Landed = time.Time{}, tunnel.Relay{}, nil, false
	return hub, true
}

// due reports that a move switches now: each device that it waits for read the notice, or the period ended (HMD-080).
func due(hub identity.Hub, list []devices.Device, now time.Time) bool {
	since := hub.Move.Announced
	if since.IsZero() || hub.NextRelay.IsZero() {
		return false
	}
	// A device with no recorded connection is waited for: an earlier version of the link recorded none.
	waitedFor := func(device devices.Device) bool {
		lately := device.Connected.IsZero() || now.Sub(device.Connected) <= recent
		return lately && now.Before(device.Expires) && device.Notified.Before(since)
	}
	return now.Sub(since) >= AnnouncePeriod || !slices.ContainsFunc(list, waitedFor)
}
