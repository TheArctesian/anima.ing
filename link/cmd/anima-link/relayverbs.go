package main

import (
	"context"
	"encoding/json"
	"errors"
	"time"

	"github.com/TheArctesian/anima/link/control"
	"github.com/TheArctesian/anima/link/hublink"
	"github.com/TheArctesian/anima/link/identity"
	"github.com/TheArctesian/anima/link/relaymove"
	"github.com/TheArctesian/anima/link/tunnel"
)

type relayStatus struct {
	Relay string `json:"relay"`
	// Nodes and Kind describe Relay; NextNodes and NextKind describe Next (HMD-083).
	Nodes     []string `json:"nodes"`
	Kind      string   `json:"kind"`
	Next      string   `json:"next,omitempty"`
	NextNodes []string `json:"nextNodes,omitempty"`
	NextKind  string   `json:"nextKind,omitempty"`
	// Since is when the hub began to move by itself to Next; absent when no such move waits (HMD-079).
	Since time.Time `json:"since,omitzero"`
	// Events are the last steps of such moves, oldest first.
	Events []identity.MoveEvent `json:"events,omitempty"`
}

type relayRequest struct {
	// Relay is "host" or "host:port", or a comma list of them for a relay of more than one node (HMD-077).
	Relay string `json:"relay"`
}

// statusOf is the answer for a hub on relay that announces next; a zero next is left out.
func statusOf(relay, next tunnel.Relay) relayStatus {
	return relayStatus{
		Relay: relay.Name(), Nodes: relay.Nodes(), Kind: relay.Kind(),
		Next: next.Name(), NextNodes: next.Nodes(), NextKind: next.Kind(),
	}
}

var errNoNextRelay = &control.Error{Code: "no_next_relay", Message: "no relay is announced; use relay.announce first"}

// relayVerbs are the two steps of a relay change by the operator (LNK-007): announce the next address, then
// switch and restart.
func relayVerbs(link *hublink.Link, mover *relaymove.Mover, stop context.CancelFunc) map[string]control.Verb {
	return map[string]control.Verb{
		"relay.show": func(context.Context, json.RawMessage) (any, error) {
			hub, err := identity.LoadHub(mover.Dir)
			status := statusOf(link.Relay(), hub.NextRelay)
			status.Since, status.Events = hub.Move.Announced, hub.Move.Events
			return status, err
		},
		"relay.announce": func(ctx context.Context, args json.RawMessage) (any, error) {
			var request relayRequest
			if err := control.Arguments(args, &request); err != nil {
				return nil, err
			}
			next, err := tunnel.OwnRelay(request.Relay)
			if errors.Is(err, tunnel.ErrBadRelay) {
				return nil, &control.Error{Code: "bad_relay", Message: err.Error()}
			}
			link.ReportKeys(ctx)
			if err := mover.Announce(next); err != nil {
				return nil, err
			}
			link.Announce(next)
			return statusOf(link.Relay(), next), nil
		},
		"relay.switch": func(ctx context.Context, _ json.RawMessage) (any, error) {
			link.ReportKeys(ctx)
			relay, err := mover.Switch()
			if errors.Is(err, identity.ErrNoNextRelay) {
				return nil, errNoNextRelay
			}
			if err != nil {
				return nil, err
			}
			stop()
			return statusOf(relay, tunnel.Relay{}), nil
		},
	}
}
