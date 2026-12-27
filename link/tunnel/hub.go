package tunnel

import (
	"context"
	"errors"
	"fmt"
	"net"
	"sync"
	"sync/atomic"
	"time"

	"github.com/tailscale/tailcat"
	"tailscale.com/ipn/ipnstate"
	"tailscale.com/tailcfg"
	"tailscale.com/types/key"
	"tailscale.com/types/logger"
)

// Errors of this package.
var (
	ErrNoAdmit    = errors.New("tunnel: a hub needs an Admit function")
	ErrNoIdentity = errors.New("tunnel: the key or the pre-shared key is not set")
	ErrStart      = errors.New("tunnel: the link did not start")
	// ErrRelay means that the relay does not carry the hub's messages; a refusing relay gives no other sign (spike K-A, 5).
	ErrRelay      = errors.New("tunnel: the relay does not carry this hub's messages; it is not reachable or it refuses this hub's key")
	ErrBadAddress = errors.New("tunnel: the hub address is not valid")
)

// startError has a fixed text: the library's text can name relay hosts and URLs (LNK-008).
type startError struct{ cause error }

func (startError) Error() string     { return ErrStart.Error() }
func (e startError) Unwrap() []error { return []error{ErrStart, e.cause} }

// Logf is the library's log sink. Its text can name keys and addresses, so it stays out of a normal log (LNK-008).
type Logf func(format string, args ...any)

func (l Logf) orDiscard() logger.Logf {
	if l == nil {
		return logger.Discard
	}
	return logger.Logf(l)
}

// HubConfig is what the hub side needs to start.
type HubConfig struct {
	Key          PrivateKey
	PresharedKey PresharedKey
	// Relay is the saved relay; when it is zero, the hub takes the nearest relay of the map at RelayMapURL.
	Relay Relay
	// RelayMapURL is empty for Tailcat's default map of shared relays.
	RelayMapURL string
	// UDPPort is the UDP port of the direct paths, so that a router or a host can open it (DRS-001). Zero, or a
	// port that is not free, gives a random one; UDPPort of the running hub tells which.
	UDPPort uint16
	// Admit decides if a device key can connect; it is not asked again while the device stays connected (LNK-002).
	Admit func(DeviceKey) bool
	// OneSession is for the tunnel of one session: the start does not wait for the relay and does not look up its
	// name. A device that connects early tries again until the relay carries this side's messages.
	OneSession bool
	// DebugLogf, if set, gets the library's log.
	DebugLogf Logf
}

// Hub is the hub side of the link.
type Hub struct {
	server *tailcat.Server
	relay  Relay
	probe  atomic.Pointer[key.NodePublic]
	// relayName is the name of the relay for the paths; a lookup in the relay map can replace it (TRL-002).
	relayName  atomic.Pointer[string]
	stopNaming context.CancelFunc
	naming     sync.WaitGroup
}

const (
	relayCheckLimit = 10 * time.Second
	relayNameLimit  = 15 * time.Second
)

// StartHub connects the hub side to its relay. ctx limits the start only.
func StartHub(ctx context.Context, cfg HubConfig) (*Hub, error) {
	return startServer(ctx, cfg, &tailcat.Server{})
}

func startServer(ctx context.Context, cfg HubConfig, server *tailcat.Server) (*Hub, error) {
	if cfg.Admit == nil {
		return nil, ErrNoAdmit
	}
	if cfg.Key.IsZero() || cfg.PresharedKey.IsZero() {
		return nil, ErrNoIdentity
	}
	hub := &Hub{}
	server.Key = cfg.Key.node
	server.PresharedKey = cfg.PresharedKey.psk
	server.Region = cfg.Relay.region
	server.DERPMapURL = cfg.RelayMapURL
	server.ListenPort = cfg.UDPPort
	server.Logf = cfg.DebugLogf.orDiscard()
	server.AllowClient = func(k key.NodePublic) bool {
		if probe := hub.probe.Load(); probe != nil && *probe == k {
			return true
		}
		return cfg.Admit(DeviceKey{k})
	}
	if err := server.StartContext(ctx); err != nil {
		return nil, startError{err}
	}
	hub.server = server
	relay := cfg.Relay
	if relay.IsZero() {
		parsed, err := tailcat.ParseAddr(server.TailcatAddr())
		if err != nil || len(parsed.Region) == 0 {
			server.Close()
			return nil, fmt.Errorf("%w: the chosen relay cannot be read", ErrStart)
		}
		relay = Relay{parsed.Region[0]}
	}
	hub.relay = relay
	if cfg.OneSession {
		hub.stopNaming = func() {}
		return hub, nil
	}
	if err := hub.checkRelay(ctx, cfg.Key.CheckKey(), cfg.DebugLogf); err != nil {
		server.Close()
		return nil, err
	}
	hub.nameRelay(cfg.RelayMapURL)
	return hub, nil
}

// nameRelay reads the name of the relay from the relay map without delaying the start.
func (h *Hub) nameRelay(mapURL string) {
	name := h.relay.RegionName()
	h.relayName.Store(&name)
	ctx, stop := context.WithTimeout(context.Background(), relayNameLimit)
	h.stopNaming = stop
	h.naming.Go(func() {
		defer stop()
		named := h.relay.NamedFrom(ctx, mapURL).RegionName()
		h.relayName.Store(&named)
	})
}

func (h *Hub) checkRelay(ctx context.Context, probeKey PrivateKey, debugLogf Logf) error {
	public := probeKey.node.Public()
	h.probe.Store(&public)
	defer func() {
		h.probe.Store(nil)
		h.server.DisconnectClient(public)
	}()
	probe, err := NewDevice(DeviceConfig{Key: probeKey, Hub: h.Address(), DebugLogf: debugLogf})
	if err != nil {
		return err
	}
	defer probe.Close()
	parent := ctx
	ctx, cancel := context.WithTimeout(ctx, relayCheckLimit)
	defer cancel()
	if probe.Register(ctx) != nil {
		if parent.Err() != nil {
			return startError{parent.Err()} // the caller's own limit, not the relay
		}
		return ErrRelay
	}
	return nil
}

// AddressOn is the address that a hub with these keys has on a relay (LNK-007).
func AddressOn(key PrivateKey, psk PresharedKey, relay Relay) Address {
	described := tailcat.ConnInfo{
		ServerPublic:      tailcat.NodePublic{NodePublic: key.node.Public()},
		ServerDiscoPublic: tailcat.DiscoPublicForNode(key.node),
		PresharedKey:      psk.psk,
		Region:            []*tailcfg.DERPRegion{relay.region},
	}
	return Address{text: described.Addr()}
}

// Address is the address that devices use. It is a secret (LNK-008).
func (h *Hub) Address() Address { return Address{text: h.server.TailcatAddr()} }

// Relay is the relay in use. Give it back at the next start, or the address changes (LNK-001).
func (h *Hub) Relay() Relay { return h.relay }

// UDPPort is the UDP port of the direct paths over IPv4.
func (h *Hub) UDPPort() uint16 { return h.server.LocalPort() }

// Listen accepts streams that devices open to one port of the hub.
func (h *Hub) Listen(port uint16) (net.Listener, error) {
	return h.server.Listen(context.Background(), "tcp", fmt.Sprintf(":%d", port))
}

// DeviceOf returns the device key that the tunnel authenticated for the
// remote address of an accepted stream.
func (h *Hub) DeviceOf(remote net.Addr) (DeviceKey, bool) {
	k, ok := h.server.PeerKey(remote)
	return DeviceKey{k}, ok
}

// Disconnect forgets a device but does not close its streams; Admit must already refuse its key (LNK-004).
func (h *Hub) Disconnect(device DeviceKey) bool { return h.server.DisconnectClient(device.node) }

// Paths reports the path of each device that the library knows; a disconnected device can stay with PathNone.
func (h *Hub) Paths() map[DeviceKey]Path {
	paths := map[DeviceKey]Path{}
	for device, peer := range h.Peers() {
		paths[device] = peer.Path
	}
	return paths
}

// Peers reports what the library knows of each device: its path, its bytes and its last handshake (LNK-019).
func (h *Hub) Peers() map[DeviceKey]Peer {
	peers := map[DeviceKey]Peer{}
	for k, peer := range h.server.Status().Peer {
		peers[DeviceKey{k}] = Peer{Path: h.pathOf(peer), Sent: peer.TxBytes, Received: peer.RxBytes, Handshake: peer.LastHandshake}
	}
	return peers
}

// pathOf names the relay of a relayed device by the hub's relay: the hub has one relay, so the device goes through it.
func (h *Hub) pathOf(peer *ipnstate.PeerStatus) Path {
	switch {
	case peer.CurAddr != "":
		return Path{Kind: PathDirect}
	case peer.Relay != "":
		name := peer.Relay
		if known := h.relayName.Load(); known != nil && *known != "" {
			name = *known
		}
		return Path{Kind: PathRelayed, Relay: name}
	default:
		return Path{Kind: PathNone}
	}
}

// Close stops the hub side.
func (h *Hub) Close() error {
	h.stopNaming()
	h.naming.Wait()
	return h.server.Close()
}

const (
	// HubPort carries the hub's own traffic.
	HubPort uint16 = 443
	// EnrolPort is where a device with an invite gives its key (LNK-003).
	EnrolPort uint16 = 444
	// NoticePort is where a device reads the hub's next address (LNK-007).
	NoticePort uint16 = 445
	// ReversePort carries a device's presence stream and the hub's dial requests (HMD-047, HMD-048).
	ReversePort uint16 = 446
	// OpenPort is where a device gives the hub a local port's connection (HMD-048).
	OpenPort uint16 = 447
	// SessionPort carries the one stream of a direct session, in a tunnel of its own (K4 Section 15.3).
	SessionPort uint16 = 448
)

// Join copies bytes both ways until both directions end, then closes both; one direction can end before the other.
func Join(a, b net.Conn) { tailcat.ProxyConns(a, b) }
