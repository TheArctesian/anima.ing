package relaykeys

import (
	"cmp"
	"slices"
	"time"

	"github.com/TheArctesian/anima/link/devices"
	"github.com/TheArctesian/anima/link/invites"
	"github.com/TheArctesian/anima/link/tunnel"
)

// The kinds of a key in a report, in the order of a list.
const (
	hubKind    = "hub"
	checkKind  = "check"
	deviceKind = "device"
	inviteKind = "invite"
)

var kindOrder = []string{hubKind, checkKind, deviceKind, inviteKind}

type entry struct {
	Key  tunnel.DeviceKey `json:"key"`
	Kind string           `json:"kind"`
	// Until is when an invite ends; no other kind has it.
	Until time.Time `json:"until,omitzero"`
}

type report struct {
	Keys []entry `json:"keys"`
}

// Hub is what the list of a hub is made of.
type Hub struct {
	// Key is the public key of the hub, and Check that of its start check (HMD-095).
	Key, Check tunnel.DeviceKey
	Devices    *devices.Store
	// Invites is nil when no device can join.
	Invites *invites.Store
	Now     func() time.Time
}

// list is each key that the relay must admit now: held are keys that a step is about to save.
func (h Hub) list(held []tunnel.DeviceKey, now time.Time) []entry {
	var keys []entry
	listed := map[tunnel.DeviceKey]bool{}
	add := func(key tunnel.DeviceKey, kind string, until time.Time) {
		if !key.IsZero() && !listed[key] {
			listed[key] = true
			keys = append(keys, entry{key, kind, until})
		}
	}
	add(h.Key, hubKind, time.Time{})
	add(h.Check, checkKind, time.Time{})
	for _, device := range h.Devices.All() {
		if now.Before(device.Expires) {
			add(device.Key, deviceKind, time.Time{})
			add(device.NextKey, deviceKind, time.Time{})
		}
	}
	for _, key := range held {
		add(key, deviceKind, time.Time{})
	}
	if h.Invites != nil {
		for _, invite := range h.Invites.All(now) {
			add(invite.Key, inviteKind, invite.Expires.UTC().Truncate(time.Second))
		}
	}
	slices.SortFunc(keys, func(a, b entry) int {
		return cmp.Or(cmp.Compare(slices.Index(kindOrder, a.Kind), slices.Index(kindOrder, b.Kind)),
			cmp.Compare(text(a.Key), text(b.Key)))
	})
	return keys
}

func text(key tunnel.DeviceKey) string {
	raw, _ := key.MarshalText() // never fails for a key
	return string(raw)
}

func sameList(a, b []entry) bool {
	return slices.EqualFunc(a, b, func(x, y entry) bool {
		return x.Key == y.Key && x.Kind == y.Kind && x.Until.Equal(y.Until)
	})
}
