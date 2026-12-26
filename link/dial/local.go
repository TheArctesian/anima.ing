package dial

import (
	"context"
	"io"
	"net"
	"strconv"
	"sync"
	"time"

	"github.com/TheArctesian/anima/link/directsession"
	"github.com/TheArctesian/anima/link/exit"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/wake"
	"github.com/TheArctesian/anima/link/workspaceauth"
	"github.com/TheArctesian/anima/link/workspacepreview"
)

const localLimit = 5 * time.Second

// Local is the device side: what a device needs to answer a request.
type Local struct {
	Update func(context.Context) (net.Conn, error)
	Relay  func() tunnel.Relay
	// Service handles permitted ports inside the app. When set, there is no fallback to loopback.
	Service func(uint16) (net.Conn, error)
	// Permit is the current local port authorization (HMD-049). A nil result denies the port.
	Permit func(port uint16) context.Context
	Hub    func(ctx context.Context) (net.Conn, error)
	RDP    func(ctx context.Context) (net.Conn, error)
	// Awake keeps the computer awake while a stream to a local port is open (TRL-003). Nil keeps nothing awake.
	Awake func(port uint16) (release func())
	// Wake sends a Wake-on-LAN packet (TRL-004). Nil refuses each request.
	Wake func(wake.MAC) error
	// Failed gets the error of each failed connection to a permitted local port. Nil keeps none.
	Failed func(port uint16, err error)
	// Exits counts the exits that this device gives other devices (UPD-013). Nil gives none, so no exit runs uncounted.
	Exits *exit.Peers
	// Sessions shows this computer in direct sessions (K4 Section 15). Nil refuses each one.
	Sessions *directsession.Shown
}

// Give answers one hub request, dialling the loopback port only when it is open.
func (l Local) Give(ctx context.Context, request Request) {
	if request.Exit != "" {
		l.offer(ctx, request)
		return
	}
	if request.Wake != nil {
		l.wakeOnLAN(ctx, request)
		return
	}
	if !request.Viewer.IsZero() {
		l.show(ctx, request)
		return
	}
	word, local, permit := l.destination(ctx, request)
	if permit != nil {
		stopLocal := closeOnRevoke(permit, local)
		defer stopLocal()
	}
	hub, err := l.Hub(ctx)
	if err != nil {
		closeIfOpen(local)
		return
	}
	if permit != nil && permit.Err() != nil {
		closeIfOpen(local)
		local, permit, word = nil, nil, WordRefused
	}
	if permit != nil {
		stopHub := closeOnRevoke(permit, hub)
		defer stopHub()
	}
	_ = hub.SetWriteDeadline(time.Now().Add(lineLimit))
	_, err = io.WriteString(hub, answerLine(request.id, word))
	_ = hub.SetWriteDeadline(time.Time{})
	if err != nil || local == nil {
		hub.Close()
		closeIfOpen(local)
		return
	}
	local, release := l.keepAwake(request.Port, local)
	defer release()
	tunnel.Join(local, hub)
}

// keepAwake makes the first bytes of the hub keep the computer awake until release (TRL-003). A TCP check of
// the port sends no byte and so keeps nothing awake; a client of a remote display always sends.
func (l Local) keepAwake(port uint16, local net.Conn) (net.Conn, func()) {
	if port == 0 || l.Awake == nil {
		return local, func() {}
	}
	// Join waits for both of its copies, so release reads ended after the last write.
	var ended func()
	spoken := &firstBytes{Conn: local, first: func() { ended = l.Awake(port) }}
	return spoken, func() {
		if ended != nil {
			ended()
		}
	}
}

// firstBytes calls first once, before the first bytes that go to the local port.
type firstBytes struct {
	net.Conn
	once  sync.Once
	first func()
}

func (f *firstBytes) Write(p []byte) (int, error) {
	if len(p) > 0 {
		f.once.Do(f.first)
	}
	return f.Conn.Write(p)
}

// CloseWrite keeps the half close of the local connection for Join.
func (f *firstBytes) CloseWrite() error {
	if half, ok := f.Conn.(interface{ CloseWrite() error }); ok {
		return half.CloseWrite()
	}
	return f.Conn.Close()
}

func (l Local) destination(ctx context.Context, request Request) (string, net.Conn, context.Context) {
	var conn net.Conn
	var err error
	switch {
	case request.Update:
		if l.Update == nil {
			return WordRefused, nil, nil
		}
		conn, err = l.Update(ctx)
	case request.Provider != nil:
		conn, err = workspaceauth.Connect(ctx, *request.Provider)
	case request.Preview != nil:
		conn, err = workspacepreview.Connect(ctx, *request.Preview)
	default:
		return l.connect(ctx, request.Port)
	}
	if err != nil || conn == nil {
		closeIfOpen(conn)
		return WordRefused, nil, nil
	}
	return WordOK, conn, nil
}

func (l Local) connect(ctx context.Context, port uint16) (string, net.Conn, context.Context) {
	if l.Permit == nil {
		return WordRefused, nil, nil
	}
	permit := l.Permit(port)
	if permit == nil || permit.Err() != nil {
		return WordRefused, nil, nil
	}
	ctx, cancel := context.WithTimeout(ctx, localLimit)
	defer cancel()
	stopDial := context.AfterFunc(permit, cancel)
	defer stopDial()
	local, err := l.dial(ctx, port)
	if permit.Err() != nil {
		closeIfOpen(local)
		return WordRefused, nil, nil
	}
	if err != nil {
		if l.Failed != nil {
			l.Failed(port, err)
		}
		return WordClosed, nil, nil
	}
	return WordOK, local, permit
}

func (l Local) dial(ctx context.Context, port uint16) (net.Conn, error) {
	if l.Service != nil {
		return l.Service(port)
	}
	if port == 3389 && l.RDP != nil {
		return l.RDP(ctx)
	}
	var dialer net.Dialer
	return dialer.DialContext(ctx, "tcp", net.JoinHostPort("127.0.0.1", strconv.Itoa(int(port))))
}

func closeOnRevoke(permit context.Context, stream net.Conn) func() bool {
	return context.AfterFunc(permit, func() { stream.Close() })
}

func closeIfOpen(local net.Conn) {
	if local != nil {
		local.Close()
	}
}
