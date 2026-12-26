// Package hublink is the hub side of the link: it sends each stream of a permitted device to the hub.
package hublink

import (
	"context"
	"errors"
	"io"
	"io/fs"
	"log/slog"
	"net"
	"net/netip"
	"sync"
	"sync/atomic"
	"time"

	"github.com/TheArctesian/anima/link/devices"
	"github.com/TheArctesian/anima/link/dial"
	"github.com/TheArctesian/anima/link/identity"
	"github.com/TheArctesian/anima/link/invites"
	"github.com/TheArctesian/anima/link/presence"
	"github.com/TheArctesian/anima/link/relaykeys"
	"github.com/TheArctesian/anima/link/statedir"
	"github.com/TheArctesian/anima/link/traffic"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/wake"
	"github.com/TheArctesian/anima/link/workspaceauth"
	"github.com/TheArctesian/anima/link/workspacepreview"
)

const (
	targetDialLimit = 5 * time.Second
	// closeGrace lets a stream's close reach the device before the tunnel drops it; the tunnel gives no sign of arrival.
	closeGrace = 500 * time.Millisecond
	// DefaultSweep bounds how long an expired key or a cut revocation stays connected (LNK-004, LNK-005).
	DefaultSweep = 30 * time.Second
)

// Config is what a hub link needs to start.
type Config struct {
	Identity identity.Hub
	// Target is the path of the hub's socket for the link, or a loopback address; only a socket gets the device header.
	Target string
	// Devices is the list of permitted devices, asked when a device connects and for each stream (LNK-002).
	Devices *devices.Store
	// Invites lets devices join with an invite (LNK-003). Nil means that no device can join.
	Invites *invites.Store
	// UDPPort is the UDP port of the direct paths (DRS-002). Zero means a random one.
	UDPPort uint16
	// Controller is where the keys go when the relay admits only known keys (HMD-094). Zero means no report.
	Controller relaykeys.Controller
	// Now is the clock. Nil means the system clock.
	Now func() time.Time
	// RelayMapURL is the relay map at the first start; empty means Tailcat's default map of shared relays.
	RelayMapURL string
	// Sweep is how often devices that are no longer permitted are disconnected. Zero means DefaultSweep.
	Sweep time.Duration
	// Log gets what the operator must know. Nil means no log.
	Log       *slog.Logger
	DebugLogf tunnel.Logf
}

// Link is a running hub link.
type Link struct {
	exitOrders sync.Mutex
	hub        *tunnel.Hub
	ownKey     tunnel.DeviceKey
	target     target
	log        *slog.Logger
	devices    *devices.Store
	invites    *invites.Store
	now        func() time.Time
	streams    streams
	present    presence.Book
	asked      dial.Desk
	traffic    traffic.Totals

	// enrolling limits the enrolments that run at one time; enrolments waits for them when the hub link stops.
	enrolling  chan struct{}
	enrolments sync.WaitGroup

	identity identity.Hub
	next     atomic.Pointer[tunnel.Address]

	// keys reports to the relay controller; nil when none is given. reporting waits for its watch.
	keys      *relaykeys.Reporter
	reporting sync.WaitGroup

	listeners []net.Listener
	closeOnce sync.Once
	stopped   chan struct{}
	accepting chan struct{}
}

// Start connects the hub link to its relay and starts to accept streams. ctx limits the start only.
func Start(ctx context.Context, cfg Config) (*Link, error) {
	to, err := parseTarget(cfg.Target)
	if err != nil {
		return nil, err
	}
	link := newLink(cfg, to)
	// A relay that checks keys must hold them before the hub connects. A report that is not taken leaves
	// the answer to the relay: it refuses a key that it does not know (ErrRelay).
	_ = link.keys.Report(ctx)
	link.hub, err = tunnel.StartHub(ctx, tunnel.HubConfig{
		Key:          cfg.Identity.Key,
		PresharedKey: cfg.Identity.PresharedKey,
		Relay:        cfg.Identity.Relay,
		RelayMapURL:  cfg.RelayMapURL,
		UDPPort:      cfg.UDPPort,
		Admit:        link.admitted,
		DebugLogf:    cfg.DebugLogf,
	})
	if err != nil {
		return nil, err
	}
	serve := map[uint16]func(net.Conn){tunnel.HubPort: link.forward, tunnel.NoticePort: link.notify, tunnel.ReversePort: link.hear, tunnel.OpenPort: link.give}
	if link.invites != nil {
		serve[tunnel.EnrolPort] = link.enrol
	}
	for port, handle := range serve {
		listener, err := link.hub.Listen(port)
		if err != nil {
			link.Close()
			return nil, err
		}
		link.listeners = append(link.listeners, listener)
		go link.accept(listener, handle)
	}
	sweep := cfg.Sweep
	if sweep <= 0 {
		sweep = DefaultSweep
	}
	go link.sweep(sweep)
	link.reporting.Go(func() { link.keys.Watch(link.stopped, sweep) })
	return link, nil
}

func newLink(cfg Config, to target) *Link {
	link := &Link{
		target: to, log: cfg.Log, devices: cfg.Devices, invites: cfg.Invites, now: cfg.Now,
		ownKey: cfg.Identity.Key.Public(), enrolling: make(chan struct{}, maxEnrolments), identity: cfg.Identity,
		stopped: make(chan struct{}), accepting: make(chan struct{}, 2),
	}
	if link.log == nil {
		link.log = slog.New(slog.NewTextHandler(io.Discard, nil))
	}
	if link.now == nil {
		link.now = time.Now
	}
	if !cfg.Identity.NextRelay.IsZero() {
		link.Announce(cfg.Identity.NextRelay)
	}
	link.keys = relaykeys.New(cfg.Controller, relaykeys.Hub{
		Key: link.ownKey, Check: cfg.Identity.Key.CheckKey().Public(),
		Devices: cfg.Devices, Invites: cfg.Invites, Now: link.now,
	}, link.log)
	return link
}

// Address is the address that devices use. It is a secret (LNK-008).
func (l *Link) Address() tunnel.Address { return l.hub.Address() }

// Relay is the relay in use. The caller saves it with the identity (LNK-001).
func (l *Link) Relay() tunnel.Relay { return l.hub.Relay() }

// UDPPort is the UDP port of the direct paths now (DRS-002).
func (l *Link) UDPPort() uint16 { return l.hub.UDPPort() }

// Path reports how the traffic of one device reaches the hub now (LNK-006).
func (l *Link) Path(device tunnel.DeviceKey) tunnel.Path {
	if path, known := l.hub.Paths()[device]; known {
		return path
	}
	return tunnel.Path{Kind: tunnel.PathNone}
}

// Peers reads the tunnel once and gives what it knows of each key; it keeps the bytes of each device (LNK-019).
func (l *Link) Peers() map[tunnel.DeviceKey]tunnel.Peer {
	peers := l.hub.Peers()
	l.traffic.Read(peers, l.devices.AddressOf)
	return peers
}

// Bytes are the bytes to and from a device since the hub link started, by its link address (LNK-019).
func (l *Link) Bytes(device netip.Addr) (sent, received int64) { return l.traffic.Of(device) }

// Streams is the number of open streams of one device.
func (l *Link) Streams(device tunnel.DeviceKey) int { return l.streams.count(device) }

// Close stops the hub link and returns when each stream is closed. A second call does nothing.
func (l *Link) Close() error {
	var err error
	l.closeOnce.Do(func() {
		l.streams.closing()
		close(l.stopped)
		for _, listener := range l.listeners {
			listener.Close()
		}
		for range l.listeners {
			<-l.accepting
		}
		l.streams.closeAll()
		l.enrolments.Wait()
		l.reporting.Wait()
		err = l.hub.Close()
	})
	return err
}

func (l *Link) accept(listener net.Listener, handle func(net.Conn)) {
	defer func() { l.accepting <- struct{}{} }()
	for {
		stream, err := listener.Accept()
		if err != nil {
			if !l.streams.isClosing() {
				l.log.Error("the hub link accepts no more streams", "cause", "a listener of the link ended")
			}
			return
		}
		go func() {
			l.saw(stream)
			handle(stream)
		}()
	}
}

func (l *Link) forward(stream net.Conn) {
	device, known := l.hub.DeviceOf(stream.RemoteAddr())
	if !known {
		stream.Close()
		return
	}
	if !l.streams.add(device, stream) {
		l.log.Warn("a stream was refused: the hub link has stopped or a stream limit is reached", "device", device)
		stream.Close()
		return
	}
	defer l.streams.remove(device, stream)
	// The list is asked after the stream is recorded, so a revocation either closes the stream or it is refused here.
	address, permitted := l.devices.AddressOf(device)
	if !permitted || l.devices.ExitOnly(device) {
		stream.Close()
		return
	}
	hub, err := l.target.dial()
	if err != nil {
		l.log.Warn("the hub did not accept a connection from the link", "device", device, "cause", dialFault(err))
		stream.Close()
		return
	}
	if l.target.socket != "" && !named(hub, address, stream) {
		stream.Close()
		hub.Close()
		return
	}
	tunnel.Join(stream, hub)
}

// Seen is the time of the last "here" line of a device since the hub link started (HMD-047).
func (l *Link) Seen(device netip.Addr) (time.Time, bool) { return l.present.Seen(device) }

func (l *Link) hear(stream net.Conn) {
	defer stream.Close()
	key, known := l.hub.DeviceOf(stream.RemoteAddr())
	if !known || !l.streams.add(key, stream) {
		return
	}
	defer l.streams.remove(key, stream)
	device, permitted := l.devices.AddressOf(key)
	if !permitted {
		return
	}
	if replaced := l.present.Hold(device, stream); replaced != nil {
		replaced.Close()
	}
	defer l.present.Release(device, stream)
	presence.Read(stream, func() { l.present.Saw(device, l.now()) })
}

// Open asks a device for one of its local ports and returns the stream (HMD-048).
// The caller calls release when it has finished with the stream. The errors are those of package dial.
func (l *Link) Open(ctx context.Context, device netip.Addr, port uint16) (stream net.Conn, release func(), err error) {
	return l.asked.Open(ctx, device, port, func(line string) error { return l.present.Write(device, line) })
}

func (l *Link) give(stream net.Conn) {
	defer stream.Close()
	key, known := l.hub.DeviceOf(stream.RemoteAddr())
	if !known || !l.streams.add(key, stream) {
		return
	}
	defer l.streams.remove(key, stream)
	device, permitted := l.devices.AddressOf(key)
	if !permitted {
		return
	}
	l.asked.Deliver(device, stream)
}

func named(hub net.Conn, device netip.Addr, stream net.Conn) bool {
	header := deviceHeader(device, addrPortOf(stream.RemoteAddr()).Port(), addrPortOf(stream.LocalAddr()))
	_ = hub.SetWriteDeadline(time.Now().Add(targetDialLimit))
	_, err := hub.Write(header)
	_ = hub.SetWriteDeadline(time.Time{})
	return err == nil
}

// dialFault gives a fixed reason for the log: the error's own text holds a path.
func dialFault(err error) string {
	if errors.Is(err, statedir.ErrExposed) {
		return "other users can reach the hub's socket or its folder"
	}
	if errors.Is(err, fs.ErrNotExist) {
		return "the hub's socket is not there; the hub makes it when it starts"
	}
	return "no answer"
}

// InternetExit binds an operator request to the selected enrolled node.
func (l *Link) InternetExit(ctx context.Context, target, caller tunnel.DeviceKey) (string, error) {
	addr, ok := l.devices.AddressOf(target)
	if !ok || !l.devices.Permits(caller) || l.devices.ExitOnly(caller) || target == caller {
		return "", dial.ErrRefused
	}
	ctx, cancel := context.WithTimeout(ctx, dial.AnswerLimit)
	defer cancel()
	lease := dial.ExitLease{Caller: caller, Permitted: func() bool { return l.devices.Permits(target) && l.devices.Permits(caller) }}
	code, err := l.asked.Exit(ctx, addr, lease, func(line string) error { return l.present.Write(addr, line) })
	if !lease.Permitted() {
		return "", dial.ErrRefused
	}
	return code, err
}

// OpenPreview asks the enrolled node to connect a leased workspace endpoint.
func (l *Link) OpenPreview(ctx context.Context, device netip.Addr, preview workspacepreview.Open) (net.Conn, func(), error) {
	return l.asked.OpenPreview(ctx, device, preview, func(line string) error { return l.present.Write(device, line) })
}

// OpenProvider asks the enrolled node to open a transient workspace sign-in stream.
func (l *Link) OpenProvider(ctx context.Context, device netip.Addr, login workspaceauth.Login) (net.Conn, func(), error) {
	return l.asked.OpenProvider(ctx, device, login, func(line string) error { return l.present.Write(device, line) })
}

// OpenSession asks a device to show itself to viewer without this hub (K4 Section 15.2). A relay that admits only
// reported keys does not know the keys of one session, so with a relay controller the session goes through the hub.
func (l *Link) OpenSession(ctx context.Context, device netip.Addr, viewer tunnel.DeviceKey) (net.Conn, func(), error) {
	if l.keys != nil {
		return nil, nil, dial.ErrRefused
	}
	return l.asked.OpenSession(ctx, device, viewer, func(line string) error { return l.present.Write(device, line) })
}

// OpenUpdate asks the enrolled node for its fixed OS update socket.
func (l *Link) OpenUpdate(ctx context.Context, device netip.Addr) (net.Conn, func(), error) {
	return l.asked.OpenUpdate(ctx, device, func(line string) error { return l.present.Write(device, line) })
}

// Wake asks a device to send a Wake-on-LAN packet for mac on its local network (TRL-004). The errors are those of
// Desk.Wake.
func (l *Link) Wake(ctx context.Context, device netip.Addr, mac wake.MAC) error {
	return l.asked.Wake(ctx, device, mac, func(line string) error { return l.present.Write(device, line) })
}
