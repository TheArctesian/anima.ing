package dial

// The requests that connect one device to another device: the internet exit and the direct session.

import (
	"bufio"
	"context"
	"errors"
	"io"
	"net"
	"net/netip"
	"time"

	"github.com/TheArctesian/anima/link/directsession"
	"github.com/TheArctesian/anima/link/tunnel"
)

// ExitLease ties one caller to a live hub authorization check.
type ExitLease struct {
	Caller    tunnel.DeviceKey
	Permitted func() bool
}

// Exit requests a private offer through the target's existing presence stream.
func (d *Desk) Exit(ctx context.Context, device netip.Addr, lease ExitLease, ask func(string) error) (string, error) {
	key, err := lease.Caller.MarshalText()
	if err != nil || lease.Caller.IsZero() {
		return "", ErrBadRequest
	}
	stream, release, err := d.open(ctx, device, ask, func(id string) string { return "exit " + id + " " + string(key) + "\n" })
	if err != nil {
		return "", err
	}

	_ = stream.SetReadDeadline(time.Now().Add(32 * time.Second))
	line, err := bufio.NewReaderSize(stream, 16384).ReadSlice('\n')
	if err != nil {
		release()
		return "", ErrClosed
	}
	go func() {
		defer release()
		var b [1]byte
		for lease.Permitted() {
			_ = stream.SetReadDeadline(time.Now().Add(3 * time.Second))
			_, err := stream.Read(b[:])
			var timeout net.Error
			if !errors.As(err, &timeout) || !timeout.Timeout() {
				return
			}
		}
	}()
	return string(line[:len(line)-1]), nil
}

func (l Local) offer(ctx context.Context, request Request) {
	if l.Service != nil || l.Relay == nil || l.Exits == nil {
		return
	}
	stream, err := l.Hub(ctx)
	if err != nil {
		return
	}
	defer stream.Close()
	_ = stream.SetWriteDeadline(time.Now().Add(35 * time.Second))
	if _, err = io.WriteString(stream, answerLine(request.id, WordOK)); err != nil {
		return
	}
	ctx, cancel := context.WithCancel(ctx)
	defer cancel()
	go func() { _, _ = io.Copy(io.Discard, stream); cancel() }()
	relay := l.Relay()
	if !relay.IsZero() {
		_ = l.Exits.OfferOn(ctx, request.Exit, relay, stream)
	}
}

// show answers a request for a direct session and carries it to its end (K4 Section 15.2).
func (l Local) show(ctx context.Context, request Request) {
	word := WordOK
	if l.Relay == nil || !l.Sessions.Ready() {
		word = WordRefused
	}
	control, err := l.Hub(ctx)
	if err != nil {
		return
	}
	defer control.Close()
	_ = control.SetWriteDeadline(time.Now().Add(lineLimit))
	_, err = io.WriteString(control, answerLine(request.id, word))
	_ = control.SetWriteDeadline(time.Time{})
	if err != nil || word != WordOK {
		return
	}
	// The hub sees why a session ended from its last line, or from none.
	_ = l.Sessions.Serve(ctx, directsession.Asked{Viewer: request.Viewer, Relay: l.Relay(), Display: l.display}, control)
}

// display opens a port under the rules of a session through the hub: the owner's list, its withdrawal and the
// waking of the display.
func (l Local) display(ctx context.Context, port uint16) (net.Conn, func(), error) {
	word, local, permit := l.connect(ctx, port)
	if word != WordOK {
		return answer{word: word}.result()
	}
	withdrawn := closeOnRevoke(permit, local)
	awake, release := l.keepAwake(port, local)
	return awake, func() {
		withdrawn()
		release()
	}, nil
}
