package main

import (
	"context"
	"errors"
	"fmt"
	"log/slog"
	"maps"
	"math"
	"sync/atomic"
	"time"

	"github.com/TheArctesian/anima/link/androidnode"
	"github.com/TheArctesian/anima/link/control"
	"github.com/TheArctesian/anima/link/devices"
	"github.com/TheArctesian/anima/link/dial"
	"github.com/TheArctesian/anima/link/hublink"
	"github.com/TheArctesian/anima/link/identity"
	"github.com/TheArctesian/anima/link/invites"
	"github.com/TheArctesian/anima/link/relaykeys"
	"github.com/TheArctesian/anima/link/relaymove"
	"github.com/TheArctesian/anima/link/statedir"
	"github.com/TheArctesian/anima/link/tunnel"
)

const (
	controlSocket = "control.sock"
	// dialSocket gives the hub a connection to a device's local port (HMD-048, package dial).
	dialSocket = "dial.sock"
	startLimit = 30 * time.Second
)

// The waits of a relay move. The tests make them short.
var (
	// moveCheck is how often a running hub link looks whether its move is due (HMD-080).
	moveCheck = 30 * time.Second
	// retryPause is the wait before a new try after a start that the new relay failed (HMD-081).
	retryPause = 20 * time.Second
)

func runHub(ctx context.Context, args []string, streams stdio) error {
	flags, statePath := stateFlags("hub")
	target := flags.String("target", "", "the path of the hub's socket for the link; or a loopback address, host:port, for a service that needs no device names")
	relay := flags.String("relay", "", "the hub's relay: host or host:port, with commas between the nodes of one relay; a hub that has a different relay moves to it")
	replaceRelay := flags.Bool("replace-relay", false, "with -relay: take this relay now; the devices of a hub that had a different relay cannot follow")
	udpPort := flags.Uint("udp-port", 0, "the UDP port of the direct paths, to open in a router or a firewall; 0 for a random one")
	stopWithStdin := flags.Bool("stop-with-stdin", false, "stop when standard input closes")
	controller := flags.String("relay-keys", "", "the https URL of the controller of a relay that admits only known keys")
	tokenFile := flags.String("relay-keys-token-file", "", "with -relay-keys: the absolute path of the file that holds the token of this hub")
	if err := flags.Parse(args); err != nil || *statePath == "" || *target == "" || *udpPort > math.MaxUint16 || flags.NArg() != 0 {
		return errUsage
	}
	hub := hubRun{target: *target, udpPort: uint16(*udpPort), log: slog.New(slog.NewTextHandler(streams.err, nil))}
	var err error
	if *relay != "" {
		if hub.relay, err = tunnel.OwnRelay(*relay); err != nil {
			return err
		}
	}
	if hub.controller, err = relayController(*controller, *tokenFile); err != nil {
		return err
	}
	if hub.dir, err = statedir.Open(*statePath); err != nil {
		return err
	}
	defer hub.dir.Close()
	if hub.lists, err = openHubLists(hub.dir); err != nil {
		return err
	}
	hub.mover = &relaymove.Mover{Dir: hub.dir, Devices: hub.lists.devices, Now: time.Now, Log: hub.log}
	if *replaceRelay && !hub.relay.IsZero() {
		if err := hub.mover.Replace(hub.relay); err != nil {
			return err
		}
	}
	ctx, stop := context.WithCancel(ctx)
	defer stop()
	if *stopWithStdin {
		go stopWhenClosed(streams.in, stop)
	}
	return hub.keep(ctx, stop)
}

var errOneRelayKeysOption = errors.New("-relay-keys and -relay-keys-token-file are given together")

// relayController reads the two options that name a controller; with neither, the hub link reports nothing.
func relayController(address, tokenFile string) (relaykeys.Controller, error) {
	if address == "" && tokenFile == "" {
		return relaykeys.Controller{}, nil
	}
	if address == "" || tokenFile == "" {
		return relaykeys.Controller{}, errOneRelayKeysOption
	}
	return relaykeys.NewController(address, tokenFile)
}

type hubLists struct {
	devices *devices.Store
	invites *invites.Store
}

func openHubLists(dir *statedir.Dir) (hubLists, error) {
	permitted, err := devices.Open(dir, time.Now)
	if err != nil {
		return hubLists{}, err
	}
	open, err := invites.Open(dir)
	if err != nil {
		return hubLists{}, err
	}
	return hubLists{permitted, open}, nil
}

// hubRun is what a hub link keeps through a new start for a relay move.
type hubRun struct {
	dir    *statedir.Dir
	lists  hubLists
	mover  *relaymove.Mover
	target string
	// udpPort is the UDP port that the link is given; zero when it is given none.
	udpPort uint16
	// relay is the relay that the link is given; zero when it is given none.
	relay tunnel.Relay
	// controller takes the keys of the hub; zero when none is given.
	controller relaykeys.Controller
	log        *slog.Logger
}

// keep runs the hub link. It starts the link again after a move took a new relay, and after a start that a
// new relay failed (HMD-079, HMD-081). stop ends the command.
func (h hubRun) keep(ctx context.Context, stop context.CancelFunc) error {
	for {
		if !h.relay.IsZero() {
			if err := h.mover.Given(h.relay); err != nil {
				return err
			}
		}
		link, err := h.start(ctx)
		if err != nil {
			if err := h.again(ctx, err); err != nil {
				return err
			}
			continue
		}
		moved, err := h.serve(ctx, link, stop)
		if err != nil || !moved || ctx.Err() != nil {
			return err
		}
	}
}

func (h hubRun) start(ctx context.Context) (*hublink.Link, error) {
	hub, err := identity.LoadHub(h.dir)
	if err != nil {
		return nil, err
	}
	ctx, cancel := context.WithTimeout(ctx, startLimit)
	defer cancel()
	link, err := hublink.Start(ctx, hublink.Config{
		Identity: hub, Target: h.target, UDPPort: h.udpPort,
		Devices: h.lists.devices, Invites: h.lists.invites, Log: h.log, Controller: h.controller,
	})
	if err != nil {
		return nil, err
	}
	if h.udpPort != 0 && link.UDPPort() != h.udpPort {
		h.log.Warn("the UDP port of the direct paths is not free; the hub link uses a random one, and some devices stay relayed", "port", h.udpPort)
	}
	// A first start saves the relay it chose, so that the address stays the same (LNK-001).
	if hub.Relay.IsZero() {
		hub.Relay = link.Relay()
		if err := hub.Save(h.dir); err != nil {
			link.Close()
			return nil, err
		}
	}
	return link, nil
}

// again returns nil when the hub link must try once more after a start that failed.
func (h hubRun) again(ctx context.Context, failure error) error {
	if ctx.Err() != nil || !errors.Is(failure, tunnel.ErrRelay) && !errors.Is(failure, tunnel.ErrStart) {
		return failure
	}
	after, err := h.mover.StartFailed()
	if err != nil {
		return errors.Join(failure, err)
	}
	switch after {
	case relaymove.Back:
		return nil
	case relaymove.Retry:
		h.log.Warn("the hub link did not start on its new relay and tries again", "cause", failure)
		select {
		case <-ctx.Done():
			return failure
		case <-time.After(retryPause):
			return nil
		}
	}
	return h.withWayOut(failure)
}

// withWayOut names -replace-relay when the link was given a relay that the hub cannot move to, because it
// does not start on the relay that it has.
func (h hubRun) withWayOut(failure error) error {
	hub, err := identity.LoadHub(h.dir)
	if err != nil || h.relay.IsZero() || h.relay.SameAs(hub.Relay) {
		return failure
	}
	return fmt.Errorf("%w. The hub moves to the given relay only after it starts on the relay that it has; "+
		"to take the given relay now, add -replace-relay (its devices cannot follow)", failure)
}

// serve answers on the two sockets of a running link until ctx ends. It reports true when the hub took a new
// relay and the link must start again (HMD-080).
func (h hubRun) serve(ctx context.Context, link *hublink.Link, stop context.CancelFunc) (moved bool, err error) {
	defer link.Close()
	listener, err := h.dir.Listen(controlSocket)
	if err != nil {
		return false, err
	}
	dials, err := h.dir.Listen(dialSocket)
	if err != nil {
		return false, err
	}
	defer dials.Close()
	go dial.ServeWithUpdates(dials, dial.Destinations{
		Port: androidnode.DataPorts(link.Open), Preview: link.OpenPreview, Provider: link.OpenProvider, Update: link.OpenUpdate, Wake: link.Wake,
		Session: link.OpenSession,
	})
	if err := h.mover.Landed(); err != nil {
		return false, err
	}
	h.log.Info("the hub link is ready", "relay", link.Relay().Name(), "devices", h.lists.devices.Count())
	verbs := hubVerbs(link, h.lists.devices)
	maps.Copy(verbs, inviteVerbs(link, h.lists.invites, time.Now))
	maps.Copy(verbs, relayVerbs(link, h.mover, stop))

	running, end := context.WithCancel(ctx)
	var switched atomic.Bool
	watched := make(chan struct{})
	go func() {
		defer close(watched)
		h.mover.Watch(running, moveCheck, func() {
			switched.Store(true)
			end()
		})
	}()
	err = control.Serve(running, listener, verbs)
	end()
	<-watched
	h.log.Info("the hub link stopped")
	return switched.Load(), err
}
