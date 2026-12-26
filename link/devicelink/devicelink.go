// Package devicelink is the device side of the link: local ways to the hub, a keepalive and the presence stream.
package devicelink

import (
	"context"
	"errors"
	"net"
	"net/netip"
	"sync"
	"sync/atomic"
	"time"

	"github.com/TheArctesian/anima/link/directsession"
	"github.com/TheArctesian/anima/link/exit"
	"github.com/TheArctesian/anima/link/identity"
	"github.com/TheArctesian/anima/link/sleep"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/wake"
)

var (
	// ErrListen means that the local address is not on loopback: the local port gives the hub to whoever reaches it.
	ErrListen = errors.New("devicelink: the local address must be a loopback address and a port, for example 127.0.0.1:0")
	// ErrNotEnrolled means that the device has no hub address yet.
	ErrNotEnrolled = errors.New("devicelink: this device has no hub; it needs an invite")
)

const (
	// DefaultKeepalive keeps the link ready: a link idle for 150 s stalls at the next request (spike K-A, 3.6).
	DefaultKeepalive = 15 * time.Second
	// DefaultNoticeEvery makes the device read the hub's next address each 5 minutes with the default keepalive.
	DefaultNoticeEvery = 20
	// DefaultAnswerLimit is how long the device waits for one answer of the hub.
	DefaultAnswerLimit = 5 * time.Second
	dialLimit          = 15 * time.Second
)

// Config is what a device link needs to start.
type Config struct {
	Identity identity.Device
	// Listen is the loopback address of the local port. Port 0 takes a free port.
	Listen string
	// DaemonSocket is a Unix socket for the metrics daemon, whose token stays off a port (K8 Section 1).
	// The link closes it. Nil means none.
	DaemonSocket net.Listener
	// Keepalive is the time between pings. Zero means DefaultKeepalive.
	Keepalive time.Duration
	// AnswerLimit is the wait for one answer of the hub; a registration gets twice this. Zero means DefaultAnswerLimit.
	AnswerLimit time.Duration
	// Save keeps the device's identity when a renewal changes it (LNK-005). Nil means that the key is not renewed.
	Save func(identity.Device) error
	// NoticeEvery is the keepalives between two reads of the hub's next address (LNK-007). Zero means DefaultNoticeEvery.
	NoticeEvery int
	// LookupTXT reads the TXT records of the identity's HubName (LNK-007). Nil means the system's resolver.
	LookupTXT func(ctx context.Context, name string) ([]string, error)
	// PermitPort grants access to a local port until its context ends (HMD-048, HMD-049). Nil opens none.
	PermitPort func(port uint16) context.Context
	// Service serves authorized ports in process on sandboxed devices.
	Service func(uint16) (net.Conn, error)
	// DialRDP reaches the authenticated bundled host on Apple Silicon. Other hosts use loopback TCP.
	DialRDP func(context.Context) (net.Conn, error)
	// Awake keeps the computer and its display awake while a stream to the local port is open (TRL-003);
	// the device link calls release when the stream closes. Nil keeps nothing awake.
	Awake func(port uint16) (release func())
	// Wake sends a Wake-on-LAN packet for a computer on the local network (TRL-004). Nil refuses each request.
	Wake func(wake.MAC) error
	// Sessions shows this computer in direct sessions with other devices (DRS-008). Nil refuses each one.
	Sessions *directsession.Shown
	// LocalFailed gets the error of each failed connection to a permitted local port. Nil keeps none.
	LocalFailed func(port uint16, err error)
	// SameUser checks that a process of the OS user of the link holds the other end of a connection to the local
	// port (TRL-037). The link closes a connection that fails it before it opens a stream to the hub, so that a
	// different user of this computer cannot take the places of this device at the hub. Nil checks nothing.
	SameUser func(net.Conn) error
	// Now is the clock. A jump of it starts a probe of the hub at once (LNK-017). Nil means the system clock.
	Now       func() time.Time
	DebugLogf tunnel.Logf
}

// Link is a running device link.
type Link struct {
	listener  net.Listener
	daemon    net.Listener
	stop      context.CancelFunc
	done      sync.WaitGroup
	save      func(identity.Device) error
	lookupTXT func(ctx context.Context, name string) ([]string, error)
	now       func() time.Time
	debugLogf tunnel.Logf

	// beats and failures belong to the keepalive goroutine.
	noticeEvery, beats, failures int
	pingLimit, registerLimit     time.Duration

	mu         sync.Mutex
	device     *tunnel.Device
	saved      identity.Device
	path       tunnel.Path
	reverse    net.Conn
	presentNow chan struct{}
	offered    chan tunnel.Address
	permitPort func(port uint16) context.Context
	service    func(uint16) (net.Conn, error)
	dialRDP    func(context.Context) (net.Conn, error)
	awake      func(port uint16) (release func())
	wake       func(wake.MAC) error
	failed     func(port uint16, err error)
	sameUser   func(net.Conn) error
	otherUsers atomic.Int64
	giving     chan struct{}
	exits      exit.Peers
	sessions   *directsession.Shown
	// woke has a value when the computer slept since the last keepalive (LNK-017).
	woke chan struct{}
}

func (l *Link) tunnel() *tunnel.Device {
	l.mu.Lock()
	defer l.mu.Unlock()
	return l.device
}

func (l *Link) identity() identity.Device {
	l.mu.Lock()
	defer l.mu.Unlock()
	return l.saved
}

func (l *Link) setIdentity(device identity.Device) {
	l.mu.Lock()
	defer l.mu.Unlock()
	l.saved = device
}

func (l *Link) replaceTunnel(next *tunnel.Device, renewed identity.Device) (old *tunnel.Device) {
	l.mu.Lock()
	defer l.mu.Unlock()
	old, l.device, l.saved = l.device, next, renewed
	return old
}

// Start opens the local port and starts the keepalive and the presence stream without waiting for the hub.
// A start that fails closes Config.DaemonSocket.
func Start(cfg Config) (*Link, error) {
	link, err := start(cfg)
	if err != nil && cfg.DaemonSocket != nil {
		cfg.DaemonSocket.Close()
	}
	return link, err
}

func start(cfg Config) (*Link, error) {
	local, err := netip.ParseAddrPort(cfg.Listen)
	if err != nil || !local.Addr().IsLoopback() {
		return nil, ErrListen
	}
	if cfg.Identity.Hub.IsZero() {
		return nil, ErrNotEnrolled
	}
	device, err := tunnel.NewDevice(tunnel.DeviceConfig{Key: cfg.Identity.Key, Hub: cfg.Identity.Hub, DebugLogf: cfg.DebugLogf})
	if err != nil {
		return nil, err
	}
	listener, err := net.Listen("tcp", local.String())
	if err != nil {
		device.Close()
		return nil, err
	}
	ctx, stop := context.WithCancel(context.Background())
	link := &Link{
		device: device, saved: cfg.Identity, listener: listener, daemon: cfg.DaemonSocket, stop: stop, path: tunnel.Path{Kind: tunnel.PathNone},
		save: cfg.Save, now: cfg.Now, debugLogf: cfg.DebugLogf, presentNow: make(chan struct{}, 1), offered: make(chan tunnel.Address, 1),
		permitPort: cfg.PermitPort, service: cfg.Service, dialRDP: cfg.DialRDP, giving: make(chan struct{}, maxLocalConnections),
		awake: cfg.Awake, wake: cfg.Wake, failed: cfg.LocalFailed, sameUser: cfg.SameUser, woke: make(chan struct{}, 1),
		sessions: cfg.Sessions,
	}
	if link.now == nil {
		link.now = time.Now
	}
	link.lookupTXT = cfg.LookupTXT
	if link.lookupTXT == nil {
		link.lookupTXT = net.DefaultResolver.LookupTXT
	}
	link.pingLimit = cfg.AnswerLimit
	if link.pingLimit <= 0 {
		link.pingLimit = DefaultAnswerLimit
	}
	link.registerLimit = 2 * link.pingLimit
	link.noticeEvery = max(cfg.NoticeEvery, 0)
	if link.noticeEvery == 0 {
		link.noticeEvery = DefaultNoticeEvery
	}
	every := cfg.Keepalive
	if every <= 0 {
		every = DefaultKeepalive
	}
	link.done.Add(4)
	go link.watchSleep(ctx)
	go link.keepAlive(ctx, every)
	go link.stayPresent(ctx, every)
	go link.accept(ctx, listener, link.sameUser)
	if link.daemon != nil {
		// The daemon socket is a Unix socket in a folder of this user only, so it gets no check of the user.
		link.done.Add(1)
		go link.accept(ctx, link.daemon, nil)
	}
	return link, nil
}

// LocalAddr is the local port that reaches the hub.
func (l *Link) LocalAddr() net.Addr { return l.listener.Addr() }

// Path is the result of the last keepalive (LNK-006).
func (l *Link) Path() tunnel.Path {
	l.mu.Lock()
	defer l.mu.Unlock()
	return l.path
}

// ExitPeers is the number of other devices that use this device as an exit now (UPD-013).
func (l *Link) ExitPeers() int { return l.exits.Now() }

// OtherUserRefusals is the number of connections to the local port that the link closed since it started, because
// no process of its OS user held their other end (TRL-037).
func (l *Link) OtherUserRefusals() int { return int(l.otherUsers.Load()) }

// Close stops the device link and its streams.
func (l *Link) Close() error {
	l.stop()
	l.listener.Close()
	if l.daemon != nil {
		l.daemon.Close()
	}
	err := l.tunnel().Close()
	l.done.Wait()
	return err
}

// keepAlive registers again when the hub does not answer: a restarted hub forgot the device, and the library
// registers only at the first use (spike K-A, 3.2).
func (l *Link) keepAlive(ctx context.Context, every time.Duration) {
	defer l.done.Done()
	ticker := time.NewTicker(every)
	defer ticker.Stop()
	for {
		l.beat(ctx)
		select {
		case <-ctx.Done():
			return
		case <-ticker.C:
		case <-l.woke:
			ticker.Reset(every)
		case address := <-l.offered:
			l.keepNext(address)
		}
	}
}

// watchSleep makes the keepalive probe the hub at once after the computer slept (LNK-017). The probe connects
// again only when the hub does not answer, and it writes no new line on the presence stream: an older hub ends
// the stream at a line that is not "here".
func (l *Link) watchSleep(ctx context.Context) {
	defer l.done.Done()
	looks := time.NewTicker(sleep.Every)
	defer looks.Stop()
	var watch sleep.Watch
	watch.Slept(l.now(), sleep.Every)
	for {
		select {
		case <-ctx.Done():
			return
		case <-looks.C:
		}
		if watch.Slept(l.now(), sleep.Every) {
			select {
			case l.woke <- struct{}{}:
			default:
			}
		}
	}
}

func (l *Link) beat(ctx context.Context) {
	path, err := l.ping(ctx)
	if err != nil {
		registerCtx, cancel := context.WithTimeout(ctx, l.registerLimit)
		registered := l.tunnel().Register(registerCtx) == nil
		cancel()
		if registered {
			path, _ = l.ping(ctx)
			l.presentAgain()
		}
	}
	l.mu.Lock()
	l.path = path
	l.mu.Unlock()
	if path.Kind == tunnel.PathNone {
		l.failures++
		if l.failures >= failuresBeforeNextHub {
			l.followHub(ctx)
		}
		return
	}
	l.failures = 0
	l.renewIfDue(ctx)
	if l.beats%l.noticeEvery == 0 {
		l.readNotice(ctx)
	}
	l.beats++
}

func (l *Link) ping(ctx context.Context) (tunnel.Path, error) {
	ctx, cancel := context.WithTimeout(ctx, l.pingLimit)
	defer cancel()
	return l.tunnel().Path(ctx)
}

// accept forwards each connection of the listener to the hub; check, when not nil, refuses a connection first.
func (l *Link) accept(ctx context.Context, listener net.Listener, check func(net.Conn) error) {
	defer l.done.Done()
	for {
		local, err := listener.Accept()
		if err != nil {
			return
		}
		go l.forward(ctx, local, check)
	}
}

func (l *Link) forward(ctx context.Context, local net.Conn, check func(net.Conn) error) {
	if check != nil && check(local) != nil {
		l.otherUsers.Add(1)
		local.Close()
		return
	}
	ctx, cancel := context.WithTimeout(ctx, dialLimit)
	defer cancel()
	hub, err := l.tunnel().Dial(ctx, tunnel.HubPort)
	if err != nil {
		local.Close()
		return
	}
	tunnel.Join(local, hub)
}
