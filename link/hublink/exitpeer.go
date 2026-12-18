package hublink

import (
	"context"
	"crypto/rand"
	"errors"
	"regexp"
	"time"

	"github.com/TheArctesian/anima/link/invites"
	"github.com/TheArctesian/anima/link/tunnel"
)

// ExitRequest is private control input. No caller-supplied device key is accepted.
type ExitRequest struct {
	Action string `json:"action"`
	Order  string `json:"order"`
	Region string `json:"region"`
	Until  int64  `json:"until"`
}

// ExitReply includes an invite only on the first issue.
type ExitReply struct {
	State  string `json:"state"`
	Invite string `json:"invite,omitempty"`
	Key    string `json:"key,omitempty"`
}

var orderID = regexp.MustCompile("^[a-f0-9]{32}$")
var regionID = regexp.MustCompile("^[a-z0-9]{1,16}$")

// ExitPeer serializes issuance and retirement with consumption of the invitation.
func (l *Link) ExitPeer(ctx context.Context, r ExitRequest) (ExitReply, error) {
	if !orderID.MatchString(r.Order) || !regionID.MatchString(r.Region) || l.invites == nil {
		return ExitReply{}, invites.ErrBadInvite
	}
	l.exitOrders.Lock()
	defer l.exitOrders.Unlock()
	now := l.now()
	name := "exit-" + r.Region + "-vpn-" + r.Order[:8]
	until := time.Unix(r.Until, 0).UTC()
	state := ExitReply{State: "absent"}
	for _, invite := range l.invites.All(now) {
		if invite.ExitOrder != r.Order {
			continue
		}
		if name != invite.Name || !until.Equal(invite.Expires) {
			return ExitReply{}, invites.ErrBadInvite
		}
		if r.Action == "retire" {
			if _, err := l.invites.Use(invite.Key, now); err != nil {
				return ExitReply{}, err
			}
			l.keys.Changed()
		} else {
			state.State = "pending"
		}
	}
	for _, peer := range l.devices.All() {
		if peer.ExitOrder != r.Order {
			continue
		}
		if peer.Name != name || !until.Equal(peer.Expires) {
			return ExitReply{}, invites.ErrBadInvite
		}
		if r.Action == "retire" {
			if _, err := l.Revoke(peer.Key); err != nil {
				return ExitReply{}, err
			}
			continue
		}
		if state.State != "absent" {
			return ExitReply{}, invites.ErrBadInvite
		}
		state.State = "offline"
		if l.devices.Permits(peer.Key) && l.Path(peer.Key).Kind != tunnel.PathNone {
			key, err := peer.Key.MarshalText()
			if err != nil {
				return ExitReply{}, err
			}
			state = ExitReply{State: "online", Key: string(key)}
		}
	}
	switch r.Action {
	case "status", "retire":
		return state, nil
	case "issue":
		if state.State != "absent" {
			return ExitReply{}, invites.ErrBadInvite
		}
		secret, record, err := l.invites.MakeExit(l.Address(), name, now, rand.Reader, r.Order, until)
		if err != nil {
			return ExitReply{}, err
		}
		if err = l.keys.Report(ctx); err != nil {
			_, cancel := l.invites.Use(record.Key, l.now())
			return ExitReply{}, errors.Join(err, cancel)
		}
		return ExitReply{State: "pending", Invite: secret.Reveal()}, nil
	default:
		return ExitReply{}, invites.ErrBadInvite
	}
}
