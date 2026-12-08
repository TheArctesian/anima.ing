package hublink

import (
	"encoding/json"
	"io"
	"net"
	"time"

	"github.com/TheArctesian/anima/link/invites"
	"github.com/TheArctesian/anima/link/tunnel"
)

// A relay change moves the hub's address (LNK-007): devices learn the next address on the notice port before
// the link restarts on the new relay, so a connected device needs no new invite.

// Announce offers permitted devices the hub's address on relay next, and returns that address.
func (l *Link) Announce(next tunnel.Relay) tunnel.Address {
	address := tunnel.AddressOn(l.identity.Key, l.identity.PresharedKey, next)
	l.next.Store(&address)
	return address
}

func (l *Link) notify(stream net.Conn) {
	defer stream.Close()
	device, known := l.hub.DeviceOf(stream.RemoteAddr())
	if !known || !l.devices.Permits(device) {
		return
	}
	var notice invites.Notice
	next := l.next.Load()
	if next != nil {
		notice.NextHub = next.Reveal()
	}
	_ = stream.SetDeadline(time.Now().Add(enrolLimit))
	if json.NewEncoder(stream).Encode(notice) == nil && next != nil {
		l.recordRead(stream, device)
	}
}

// recordRead records a device that read the notice of a move that the hub makes by itself (HMD-080). A device
// ends the stream after it has read the line, so a stream that does not end in time counts as not read.
func (l *Link) recordRead(stream net.Conn, device tunnel.DeviceKey) {
	announced := l.identity.Move.Announced
	if announced.IsZero() {
		return
	}
	if _, err := io.Copy(io.Discard, stream); err != nil {
		return
	}
	if err := l.devices.ReadNotice(device, announced); err != nil {
		l.log.Warn("the read of the relay notice was not recorded", "device", device, "cause", err)
	}
}

// seenEvery is how old the record of a connection can be before a new stream writes it again.
const seenEvery = time.Hour

// saw records that a permitted device connected: a move waits for such devices, and a device that connects
// after a switch shows that the new relay works (HMD-080, HMD-081).
func (l *Link) saw(stream net.Conn) {
	device, known := l.hub.DeviceOf(stream.RemoteAddr())
	if !known || !l.devices.Permits(device) {
		return
	}
	since := l.now().Add(-seenEvery)
	if switched := l.identity.Move.Switched; switched.After(since) {
		since = switched
	}
	if err := l.devices.Connected(device, since); err != nil {
		l.log.Warn("the connection of a device was not recorded", "device", device, "cause", err)
	}
}
