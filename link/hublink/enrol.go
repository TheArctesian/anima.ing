package hublink

import (
	"bufio"
	"context"
	"crypto/rand"
	"encoding/json"
	"errors"
	"io"
	"net"
	"regexp"
	"time"

	"github.com/TheArctesian/anima/link/devices"
	"github.com/TheArctesian/anima/link/invites"
	"github.com/TheArctesian/anima/link/tunnel"
)

const (
	enrolLimit       = 10 * time.Second
	enrolRequestSize = 1024
	maxEnrolments    = 16
)

func (l *Link) admitted(key tunnel.DeviceKey) bool {
	return l.devices.Permits(key) || (l.invites != nil && l.invites.Admits(key, l.now()))
}

func (l *Link) enrol(stream net.Conn) {
	defer stream.Close()
	sender, known := l.hub.DeviceOf(stream.RemoteAddr())
	if !known || !l.admitted(sender) {
		return
	}
	select {
	case l.enrolling <- struct{}{}:
		defer func() { <-l.enrolling }()
	default:
		return
	}
	l.enrolments.Add(1)
	defer l.enrolments.Done()
	_ = stream.SetDeadline(time.Now().Add(enrolLimit))
	var request invites.EnrolRequest
	line, err := bufio.NewReader(io.LimitReader(stream, enrolRequestSize)).ReadBytes('\n')
	if err != nil || json.Unmarshal(line, &request) != nil {
		return
	}
	if l.devices.Permits(sender) {
		answer(stream, l.renewOrConfirm(sender, request.Key))
		return
	}
	reply, answered := l.join(sender, request)
	if !answered {
		return
	}
	answer(stream, reply)
	stream.Close()
	l.disconnect(sender)
}

// answer gives the stream its time again: a report to the relay controller can come before the reply.
func answer(stream net.Conn, reply invites.EnrolReply) {
	_ = stream.SetDeadline(time.Now().Add(enrolLimit))
	_ = json.NewEncoder(stream).Encode(reply)
}

// join ends the invite first, so a second use fails even when this use fails later.
func (l *Link) join(temporary tunnel.DeviceKey, request invites.EnrolRequest) (reply invites.EnrolReply, answered bool) {
	l.exitOrders.Lock()
	defer l.exitOrders.Unlock()
	now := l.now()
	invite, err := l.invites.Use(temporary, now)
	if err != nil {
		return invites.EnrolReply{}, false
	}
	device := request.Key
	name := invite.Name
	if name == "" {
		name = suggestedName(request.Name)
	}
	if device == temporary || !l.deviceKey(device) {
		l.log.Warn("an invite was used with a key that cannot be a device key", "name", name)
		return invites.EnrolReply{Code: codeBadKey}, true
	}
	entry := devices.Device{Key: device, Name: name, Permitted: now.UTC(), ExitOrder: invite.ExitOrder}
	if invite.ExitOrder != "" {
		entry.Expires = invite.Expires
	}
	permitted, err := l.Permit(context.Background(), entry)
	if err != nil {
		l.log.Warn("an invite was used, but the device was not permitted", "name", name, "cause", codeOf(err))
		return invites.EnrolReply{Code: codeOf(err)}, true
	}
	l.log.Info("a device joined with an invite", "device", device, "name", name)
	return invites.EnrolReply{OK: true, Expires: permitted.Expires}, true
}

func suggestedName(name string) string {
	if devices.ValidName(name) == nil {
		return name
	}
	return "Device"
}

// renewOrConfirm serves a permitted device (LNK-005): a stream from its next key proves it holds that key.
func (l *Link) renewOrConfirm(sender, next tunnel.DeviceKey) invites.EnrolReply {
	promotion, err := l.devices.Promote(sender)
	if err != nil {
		l.log.Error("a renewed key could not be saved", "device", sender)
		return invites.EnrolReply{Code: codeOf(err)}
	}
	if promotion != nil {
		l.log.Info("a device renewed its key", "device", sender, "replaced", promotion.Replaced, "name", promotion.Device.Name)
		l.disconnect(promotion.Replaced)
		l.keys.Changed()
		return invites.EnrolReply{OK: true, Expires: promotion.Device.Expires}
	}
	if !l.deviceKey(next) {
		return invites.EnrolReply{Code: codeBadKey}
	}
	if err := l.devices.Renewable(sender, next); err != nil {
		return invites.EnrolReply{Code: codeOf(err)}
	}
	// The relay must admit the next key before the device uses it (HMD-096).
	release, err := l.keys.Hold(context.Background(), next)
	defer release()
	if err != nil {
		return invites.EnrolReply{Code: codeOf(err)}
	}
	device, err := l.devices.Renew(sender, next)
	if err != nil {
		return invites.EnrolReply{Code: codeOf(err)}
	}
	l.log.Info("a device gave its next key", "device", sender, "name", device.Name)
	return invites.EnrolReply{OK: true}
}

const codeBadKey = "bad_key"

// Permit adds a device to the list after the relay took its key; a device that is not permitted stays out
// of the list (LNK-002, HMD-096).
func (l *Link) Permit(ctx context.Context, device devices.Device) (devices.Device, error) {
	release, err := l.keys.Hold(ctx, device.Key)
	defer release()
	if err != nil {
		return devices.Device{}, err
	}
	return l.devices.Permit(device)
}

// Invite makes an invite whose temporary key the relay admits; with no such relay answer, it gives none
// (LNK-003, HMD-096).
func (l *Link) Invite(ctx context.Context, name string) (invites.Invite, invites.Record, error) {
	return l.InviteFor(ctx, name, invites.Life)
}

// InviteFor makes an invite that ends after life, which is at most invites.Life.
func (l *Link) InviteFor(ctx context.Context, name string, life time.Duration) (invites.Invite, invites.Record, error) {
	now := l.now()
	invite, record, err := l.invites.MakeUntil(l.Address(), invites.Record{Name: name, Expires: now.Add(life)}, now, rand.Reader)
	if err != nil {
		return invites.Invite{}, invites.Record{}, err
	}
	if err := l.keys.Report(ctx); err != nil {
		return invites.Invite{}, invites.Record{}, errors.Join(err, l.invites.Cancel(record.Key.Fingerprint(), l.now()))
	}
	return invite, record, nil
}

// CancelInvite ends the open invite with the fingerprint id, and withdraws its key from the relay.
func (l *Link) CancelInvite(id string) error {
	defer l.keys.Changed()
	return l.invites.Cancel(id, l.now())
}

// ReportKeys sends the keys to the relay controller now, before a step of a relay move (HMD-079). A list
// that is not taken is in the log and goes again later.
func (l *Link) ReportKeys(ctx context.Context) { _ = l.keys.Report(ctx) }

// deviceKey refuses an open invite's temporary key, which any later reader of the invite could make (LNK-003).
func (l *Link) deviceKey(key tunnel.DeviceKey) bool {
	return key != l.ownKey && !l.invites.Admits(key, l.now())
}

func codeOf(err error) string {
	var rule interface {
		error
		Code() string
	}
	if errors.As(err, &rule) {
		return rule.Code()
	}
	return "refused"
}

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
	record := invites.Record{Name: name, Expires: until, ExitOrder: r.Order}
	pending, err := l.exitInvite(r, record, now)
	if err != nil {
		return ExitReply{}, err
	}
	state, err := l.exitDevice(r, record, pending)
	if err != nil {
		return ExitReply{}, err
	}
	switch r.Action {
	case "status", "retire":
		return state, nil
	case "issue":
		if state.State != "absent" {
			return ExitReply{}, invites.ErrBadInvite
		}
		secret, record, err := l.invites.MakeExit(l.Address(), record, now, rand.Reader)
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

func (l *Link) exitInvite(r ExitRequest, binding invites.Record, now time.Time) (ExitReply, error) {
	state := ExitReply{State: "absent"}
	for _, invite := range l.invites.All(now) {
		if invite.ExitOrder != r.Order {
			continue
		}
		if binding.Name != invite.Name || !binding.Expires.Equal(invite.Expires) {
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
	return state, nil
}
func (l *Link) exitDevice(r ExitRequest, binding invites.Record, state ExitReply) (ExitReply, error) {
	for _, peer := range l.devices.All() {
		if peer.ExitOrder != r.Order {
			continue
		}
		if peer.Name != binding.Name || !binding.Expires.Equal(peer.Expires) {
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
		reply, err := l.exitStatus(peer)
		if err != nil {
			return ExitReply{}, err
		}
		state = reply
	}
	return state, nil
}
func (l *Link) exitStatus(peer devices.Device) (ExitReply, error) {
	var state ExitReply
	state.State = "offline"
	if l.devices.Permits(peer.Key) && l.Path(peer.Key).Kind != tunnel.PathNone {
		key, err := peer.Key.MarshalText()
		if err != nil {
			return ExitReply{}, err
		}
		state = ExitReply{State: "online", Key: string(key)}
	}
	return state, nil
}
