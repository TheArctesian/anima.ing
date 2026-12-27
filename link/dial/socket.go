package dial

import (
	"context"
	"github.com/TheArctesian/anima/link/workspaceauth"
	"github.com/TheArctesian/anima/link/workspacepreview"
	"io"
	"net"
	"net/netip"
	"strings"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
)

// Opener gives the connection to a device's local port, as Desk.Open does.
type Opener func(ctx context.Context, device netip.Addr, port uint16) (stream net.Conn, release func(), err error)

// Serve answers the hub link's dial socket, one request per connection, until the listener ends.
func Serve(listener net.Listener, open Opener) { ServeWithPreviews(listener, open, nil) }

// PreviewOpener opens a leased workspace preview through the link.
type PreviewOpener func(context.Context, netip.Addr, workspacepreview.Open) (net.Conn, func(), error)

// ServeWithPreviews adds namespace-bound previews on the existing private hub socket.
func ServeWithPreviews(listener net.Listener, open Opener, preview PreviewOpener) {
	ServeWithProviders(listener, open, preview, nil)
}

// ProviderOpener opens a human provider sign-in stream through the link.
type ProviderOpener func(context.Context, netip.Addr, workspaceauth.Login) (net.Conn, func(), error)

// ServeWithProviders adds transient human sign-in on the private hub socket.
func ServeWithProviders(listener net.Listener, open Opener, preview PreviewOpener, provider ProviderOpener) {
	ServeWithUpdates(listener, Destinations{Port: open, Preview: preview, Provider: provider})
}

// UpdateOpener connects to the fixed OS controller on one enrolled peer.
type UpdateOpener func(context.Context, netip.Addr) (net.Conn, func(), error)

// Showing is a direct session that the hub asks for (K4 Section 15.2). Viewer is the key that the device Client
// made for this session.
type Showing struct {
	Device, Client netip.Addr
	Viewer         tunnel.DeviceKey
}

// SessionOpener opens the control stream of a direct session with one enrolled peer (K4 Section 15.2).
type SessionOpener func(ctx context.Context, asked Showing) (net.Conn, func(), error)

// Destinations lists the permitted destinations on a private hub socket.
// A missing opener disables that operation.
type Destinations struct {
	Port     Opener
	Preview  PreviewOpener
	Provider ProviderOpener
	Update   UpdateOpener
	Wake     WakeAsker
	Session  SessionOpener
}

// ServeWithUpdates serves the enabled destinations on the private hub socket.
func ServeWithUpdates(listener net.Listener, services Destinations) {
	for {
		local, err := listener.Accept()
		if err != nil {
			return
		}
		go services.serve(local)
	}
}

func (s Destinations) dial(ctx context.Context, line string) (net.Conn, func(), error) {
	if address, updating := strings.CutPrefix(line, "os-update "); updating {
		addr, err := netip.ParseAddr(address)
		if err != nil || !addr.Is6() || addr.Zone() != "" || s.Update == nil {
			return nil, nil, ErrBadRequest
		}
		return s.Update(ctx, addr)
	}
	if device, port, ok := parseDial(line); ok && s.Port != nil {
		return s.Port(ctx, device, port)
	}
	fields := strings.Split(line, " ")
	if asked, ok := parseShowing(fields); ok && s.Session != nil {
		return s.Session(ctx, asked)
	}
	return s.addressed(ctx, fields)
}

func (s Destinations) addressed(ctx context.Context, fields []string) (net.Conn, func(), error) {
	if len(fields) != 3 {
		return nil, nil, ErrBadRequest
	}
	address, err := netip.ParseAddr(fields[1])
	if err != nil {
		return nil, nil, ErrBadRequest
	}
	switch {
	case fields[0] == "provider" && s.Provider != nil:
		request, decodeErr := workspaceauth.Decode(fields[2])
		if decodeErr == nil {
			return s.Provider(ctx, address, request)
		}
	case fields[0] == "preview" && s.Preview != nil:
		request, decodeErr := workspacepreview.Decode(fields[2])
		if decodeErr == nil {
			return s.Preview(ctx, address, request)
		}
	}
	return nil, nil, ErrBadRequest
}

func (s Destinations) serve(local net.Conn) {
	_ = local.SetDeadline(time.Now().Add(lineLimit))
	line, read := readLine(local)
	if !read {
		say(local, WordBadRequest)
		local.Close()
		return
	}
	ctx, cancel := context.WithTimeout(context.Background(), AnswerLimit)
	defer cancel()
	if strings.HasPrefix(line, "wake ") {
		say(local, s.wakeLine(ctx, line))
		local.Close()
		return
	}
	stream, release, err := s.dial(ctx, line)
	cancel()
	if err != nil {
		say(local, Word(err))
		local.Close()
		return
	}
	defer release()
	if !say(local, WordOK) {
		local.Close()
		stream.Close()
		return
	}
	_ = local.SetDeadline(time.Time{})
	tunnel.Join(local, stream)
}

func say(local net.Conn, word string) bool {
	_ = local.SetWriteDeadline(time.Now().Add(lineLimit))
	_, err := io.WriteString(local, word+"\n")
	return err == nil
}
