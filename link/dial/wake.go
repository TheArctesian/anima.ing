package dial

import (
	"context"
	"errors"
	"io"
	"net/netip"
	"time"

	"github.com/TheArctesian/anima/link/wake"
)

// WakeAsker asks a device of the link to send a Wake-on-LAN packet on its local network, as Desk.Wake does.
type WakeAsker func(ctx context.Context, device netip.Addr, mac wake.MAC) error

// Wake asks a device to send a Wake-on-LAN packet for mac on its local network and waits for its answer (TRL-004).
// The errors are ErrNotConnected, ErrRefused and ErrTimeout: an older device ignores the request.
func (d *Desk) Wake(ctx context.Context, device netip.Addr, mac wake.MAC, ask func(string) error) error {
	_, release, err := d.open(ctx, device, ask, func(id string) string { return "wake " + id + " " + mac.String() + "\n" })
	if errors.Is(err, ErrClosed) {
		return ErrRefused
	}
	if err != nil {
		return err
	}
	// The hub link closes the stream when Deliver returns.
	release()
	return nil
}

// wakeOnLAN sends the packet and answers "ok" when at least one packet went out, else "refused".
func (l Local) wakeOnLAN(ctx context.Context, request Request) {
	word := WordRefused
	if l.Wake != nil && l.Wake(*request.Wake) == nil {
		word = WordOK
	}
	hub, err := l.Hub(ctx)
	if err != nil {
		return
	}
	defer hub.Close()
	_ = hub.SetWriteDeadline(time.Now().Add(lineLimit))
	_, _ = io.WriteString(hub, answerLine(request.id, word))
}

// wakeLine answers the dial socket's "wake <link address> <mac>" with one word.
func (s Destinations) wakeLine(ctx context.Context, line string) string {
	device, mac, valid := parseWake(line)
	if !valid || s.Wake == nil {
		return WordBadRequest
	}
	if err := s.Wake(ctx, device, mac); err != nil {
		return Word(err)
	}
	return WordOK
}
