package main

import (
	"context"
	"encoding/json"
	"errors"
	"net/netip"
	"time"

	"github.com/TheArctesian/anima/link/androidnode"
	"github.com/TheArctesian/anima/link/control"
	"github.com/TheArctesian/anima/link/devices"
	"github.com/TheArctesian/anima/link/hublink"
	"github.com/TheArctesian/anima/link/invites"
	"github.com/TheArctesian/anima/link/tunnel"
)

type hubStatus struct {
	Role    string `json:"role"`
	Relay   string `json:"relay"`
	Devices int    `json:"devices"`
}

type listedDevice struct {
	Key tunnel.DeviceKey `json:"key"`
	// Fingerprint matches what "anima-link join" prints on the device, for the operator to compare.
	Fingerprint string     `json:"fingerprint"`
	Name        string     `json:"name"`
	Address     netip.Addr `json:"address"`
	Permitted   time.Time  `json:"permitted"`
	Expires     time.Time  `json:"expires"`
	Streams     int        `json:"streams"`
	// NextFingerprint is set while the device renews its key (LNK-005).
	NextFingerprint string `json:"nextFingerprint,omitempty"`
	// Path is "direct", "relayed" or "none" (LNK-006).
	Path  string `json:"path"`
	Relay string `json:"relay,omitempty"`
	// Seen is the last "here" line on the reverse port (HMD-047), absent when none came since the hub link started.
	Seen *time.Time `json:"seen,omitempty"`
	// Sent and Received are the bytes to and from the device since the hub link started (LNK-019).
	Sent     int64 `json:"sent"`
	Received int64 `json:"received"`
	// Handshake is the last handshake of the tunnel with the device, absent when none.
	Handshake *time.Time `json:"handshake,omitempty"`
}

type revokeRequest struct {
	Key tunnel.DeviceKey `json:"key"`
}

type revoked struct {
	StreamsClosed int `json:"streamsClosed"`
}

type permitRequest struct {
	Key  tunnel.DeviceKey `json:"key"`
	Name string           `json:"name"`
}

func hubVerbs(link *hublink.Link, permitted *devices.Store) map[string]control.Verb {
	return map[string]control.Verb{
		"exit.open": func(ctx context.Context, args json.RawMessage) (any, error) {
			var req struct{ Target, Caller tunnel.DeviceKey }
			if err := control.Arguments(args, &req); err != nil {
				return nil, err
			}
			return link.InternetExit(ctx, req.Target, req.Caller)
		},
		"android.apps": androidnode.Applications(link.Open, permitted),
		"status": func(context.Context, json.RawMessage) (any, error) {
			return hubStatus{Role: "hub", Relay: link.Relay().Name(), Devices: permitted.Count()}, nil
		},
		// The hub address is a secret: it goes only to the caller, never to a log (LNK-008).
		"address.show": func(context.Context, json.RawMessage) (any, error) {
			return link.Address().Reveal(), nil
		},
		"devices.list": func(context.Context, json.RawMessage) (any, error) {
			return listDevices(link, permitted), nil
		},
		"devices.permit": func(ctx context.Context, args json.RawMessage) (any, error) {
			var request permitRequest
			if err := control.Arguments(args, &request); err != nil {
				return nil, err
			}
			_, err := link.Permit(ctx, devices.Device{Key: request.Key, Name: request.Name})
			return nil, refusalOf(err)
		},
		"devices.revoke": func(_ context.Context, args json.RawMessage) (any, error) {
			var request revokeRequest
			if err := control.Arguments(args, &request); err != nil {
				return nil, err
			}
			closed, err := link.Revoke(request.Key)
			return revoked{closed}, refusalOf(err)
		},
	}
}

// listDevices reads the tunnel once for the path, the bytes and the handshake of each device (LNK-006, LNK-019).
func listDevices(link *hublink.Link, permitted *devices.Store) []listedDevice {
	peers := link.Peers()
	listed := []listedDevice{}
	for _, device := range permitted.All() {
		peer, known := peers[device.Key]
		if !known {
			peer.Path = tunnel.Path{Kind: tunnel.PathNone}
		}
		next := ""
		if !device.NextKey.IsZero() {
			next = device.NextKey.Fingerprint()
		}
		sent, received := link.Bytes(device.Address)
		listed = append(listed, listedDevice{
			NextFingerprint: next, Seen: utcOrNone(link.Seen(device.Address)), Handshake: utcOrNone(peer.Handshake, !peer.Handshake.IsZero()),
			Key: device.Key, Fingerprint: device.Key.Fingerprint(), Name: device.Name, Address: device.Address, Permitted: device.Permitted, Expires: device.Expires,
			Streams: link.Streams(device.Key), Path: string(peer.Path.Kind), Relay: peer.Path.Relay, Sent: sent, Received: received,
		})
	}
	return listed
}

// utcOrNone is a time for a list, or nil when it is not known.
func utcOrNone(at time.Time, known bool) *time.Time {
	if !known {
		return nil
	}
	at = at.UTC()
	return &at
}

func refusalOf(err error) error {
	var rule interface {
		error
		Code() string
	}
	if errors.As(err, &rule) {
		return &control.Error{Code: rule.Code(), Message: rule.Error()}
	}
	return err
}

// inviteRequest.Minutes shortens the life of the invite; 0 gives the whole of invites.Life.
type inviteRequest struct {
	Name    string `json:"name"`
	Minutes int    `json:"minutes"`
}

func (r inviteRequest) life() time.Duration {
	if r.Minutes == 0 {
		return invites.Life
	}
	return time.Duration(r.Minutes) * time.Minute
}

// madeInvite.Invite is a secret until used or expired: it goes to the caller only, never to a log (LNK-008).
type madeInvite struct {
	Invite  string    `json:"invite"`
	Expires time.Time `json:"expires"`
}

// listedInvite.ID is the fingerprint of the invite's temporary key, which "invites.cancel" takes.
type listedInvite struct {
	ID      string    `json:"id"`
	Name    string    `json:"name"`
	Expires time.Time `json:"expires"`
}

type cancelRequest struct {
	ID string `json:"id"`
}

func inviteVerbs(link *hublink.Link, open *invites.Store, now func() time.Time) map[string]control.Verb {
	return map[string]control.Verb{
		"vpn.peer": func(ctx context.Context, args json.RawMessage) (any, error) {
			var request hublink.ExitRequest
			if err := control.Arguments(args, &request); err != nil {
				return nil, err
			}
			reply, err := link.ExitPeer(ctx, request)
			return reply, refusalOf(err)
		},
		"invites.make": func(ctx context.Context, args json.RawMessage) (any, error) {
			var request inviteRequest
			if err := control.Arguments(args, &request); err != nil {
				return nil, err
			}
			invite, record, err := link.InviteFor(ctx, request.Name, request.life())
			if err != nil {
				return nil, refusalOf(err)
			}
			return madeInvite{invite.Reveal(), record.Expires}, nil
		},
		"invites.list": func(context.Context, json.RawMessage) (any, error) {
			listed := []listedInvite{}
			for _, record := range open.All(now()) {
				listed = append(listed, listedInvite{record.Key.Fingerprint(), record.Name, record.Expires})
			}
			return listed, nil
		},
		"invites.cancel": func(_ context.Context, args json.RawMessage) (any, error) {
			var request cancelRequest
			if err := control.Arguments(args, &request); err != nil {
				return nil, err
			}
			return nil, refusalOf(link.CancelInvite(request.ID))
		},
	}
}
