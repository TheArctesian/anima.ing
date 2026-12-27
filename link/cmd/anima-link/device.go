package main

import (
	"bufio"
	"context"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"log/slog"
	"net"
	"runtime"
	"strconv"
	"strings"
	"time"

	"github.com/TheArctesian/anima/link/control"
	"github.com/TheArctesian/anima/link/devicelink"
	"github.com/TheArctesian/anima/link/directsession"
	"github.com/TheArctesian/anima/link/display"
	"github.com/TheArctesian/anima/link/identity"
	"github.com/TheArctesian/anima/link/localuser"
	"github.com/TheArctesian/anima/link/ports"
	"github.com/TheArctesian/anima/link/rdppeer"
	"github.com/TheArctesian/anima/link/statedir"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/wake"
)

type deviceStatus struct {
	Role      string           `json:"role"`
	Local     string           `json:"local"`
	PublicKey tunnel.DeviceKey `json:"publicKey"`
	// Path is "direct", "relayed" or "none" (LNK-006).
	Path      string  `json:"path"`
	LatencyMS float64 `json:"latencyMs"`
	// OpenPorts is the local ports that the hub may reach (HMD-049).
	OpenPorts []uint16 `json:"openPorts"`
	// LocalFailures is the last failed connection of each local port since the link started, with a fixed reason.
	LocalFailures []ports.Failure `json:"localFailures"`
	// ExitPeers is the number of other devices that use this device as an exit now (UPD-013).
	ExitPeers int `json:"exitPeers"`
	// OtherUserRefusals is the number of connections to the local port that came from a process of another OS
	// user and were closed since the link started (TRL-037). It holds no address.
	OtherUserRefusals int `json:"otherUserRefusals"`
}

type openPorts struct {
	Open []uint16 `json:"open"`
}

// runPorts shows or turns the device's open ports (HMD-049).
func runPorts(ctx context.Context, args []string, streams stdio) error {
	flags, statePath := stateFlags("ports")
	if err := flags.Parse(args); err != nil || *statePath == "" || (flags.NArg() != 0 && flags.NArg() != 2) {
		return errUsage
	}
	dir, err := statedir.Beside(*statePath)
	if err != nil {
		return err
	}
	if flags.NArg() == 2 {
		port, err := strconv.ParseUint(flags.Arg(1), 10, 16)
		if err != nil || (flags.Arg(0) != "on" && flags.Arg(0) != "off") {
			return errUsage
		}
		enabled := flags.Arg(0) == "on"
		change := portChoice{Port: uint16(port), Enabled: &enabled}
		if err := turnPort(ctx, *statePath, change); err != nil {
			return err
		}
	}
	open, err := ports.List(dir)
	if err != nil {
		return err
	}
	answer, err := json.Marshal(openPorts{Open: append([]uint16{}, open...)})
	if err != nil {
		return err
	}
	_, err = fmt.Fprintln(streams.out, string(answer))
	return err
}

const portTurnVerb = "ports.turn"

type portChoice struct {
	Port    uint16 `json:"port"`
	Enabled *bool  `json:"enabled"`
}

func turnPort(ctx context.Context, statePath string, change portChoice) error {
	if !ports.Allowed(change.Port, runtime.GOOS) {
		return ports.ErrNotAllowed
	}
	ctx, cancel := context.WithTimeout(ctx, 10*time.Second)
	defer cancel()
	conn, err := statedir.Dial(ctx, statePath, controlSocket)
	if err == nil {
		defer conn.Close()
		if deadline, ok := ctx.Deadline(); ok {
			_ = conn.SetDeadline(deadline)
		}
		return control.Call(conn, portTurnVerb, change, nil)
	}

	if ctx.Err() != nil {
		return ctx.Err()
	}
	// An offline edit is safe only while this process owns the directory.
	owned, err := statedir.Open(statePath)
	if err != nil {
		return err
	}
	defer owned.Close()
	return ports.Turn(owned, change.Port, *change.Enabled)
}

func turnVerb(selected *ports.Selection) control.Verb {
	return func(_ context.Context, args json.RawMessage) (any, error) {
		var change portChoice
		if err := control.Arguments(args, &change); err != nil {
			return nil, err
		}
		if change.Enabled == nil || !ports.Allowed(change.Port, runtime.GOOS) {
			return nil, &control.Error{Code: control.CodeBadRequest, Message: "Choose a supported port and whether to enable it."}
		}
		return nil, selected.Turn(change.Port, *change.Enabled)
	}
}

// listenForDaemon makes the daemon's token socket before the link starts; an empty path means none.
func listenForDaemon(path string) (net.Listener, error) {
	if path == "" {
		return nil, nil
	}
	return statedir.ListenOwned(path)
}

func bundledRDP(dir *statedir.Dir) func(context.Context) (net.Conn, error) {
	if !rdppeer.Supported {
		return nil
	}
	return func(ctx context.Context) (net.Conn, error) {
		return rdppeer.Connect(ctx, dir)
	}
}

// hooks are the two choices of the owner for the local network and the display of this computer.
type hooks struct {
	noDisplayWake, noWakeOnLAN *bool
}

func hookFlags(flags *flag.FlagSet) hooks {
	return hooks{
		noDisplayWake: flags.Bool("no-display-wake", false, "do not wake the display or keep this computer awake during a remote display session (TRL-003)"),
		noWakeOnLAN:   flags.Bool("no-wake-on-lan", false, "refuse the hub's requests to send a Wake-on-LAN packet on the local network (TRL-004)"),
	}
}

func (h hooks) awake(log *slog.Logger) func(port uint16) (release func()) {
	if *h.noDisplayWake {
		return nil
	}
	return display.New(display.System(), log).Keep
}

func (h hooks) wake() func(wake.MAC) error {
	if *h.noWakeOnLAN {
		return nil
	}
	return wake.Broadcast
}

func runDevice(ctx context.Context, args []string, streams stdio) error {
	flags, statePath := stateFlags("device")
	listen := flags.String("listen", "127.0.0.1:0", "the local loopback address, host:port")
	daemonSocket := flags.String("daemon-socket", "", "the path of a Unix socket for the metrics daemon")
	stopWithStdin := flags.Bool("stop-with-stdin", false, "stop when standard input closes")
	choices := hookFlags(flags)
	if err := flags.Parse(args); err != nil || *statePath == "" || flags.NArg() != 0 {
		return errUsage
	}
	log := slog.New(slog.NewTextHandler(streams.err, nil))

	dir, err := statedir.Open(*statePath)
	if err != nil {
		return err
	}
	defer dir.Close()
	device, err := identity.LoadDevice(dir)
	if err != nil {
		return err
	}
	forDaemon, err := listenForDaemon(*daemonSocket)
	if err != nil {
		return err
	}
	selected := ports.Selected(dir)
	failures := &ports.Failures{}
	link, err := devicelink.Start(devicelink.Config{
		Identity: device, Listen: *listen, DaemonSocket: forDaemon,
		Save:        func(renewed identity.Device) error { return renewed.Save(dir) },
		PermitPort:  selected.Permit,
		DialRDP:     bundledRDP(dir),
		Awake:       choices.awake(log),
		Wake:        choices.wake(),
		Sessions:    &directsession.Shown{Gateway: directsession.InstalledGateway(), SameUser: localuser.Check, Log: streams.err},
		LocalFailed: failures.Record,
		SameUser:    localuser.Check,
	})
	if err != nil {
		return err
	}
	defer link.Close()
	listener, err := dir.Listen(controlSocket)
	if err != nil {
		return err
	}

	ctx, stop := context.WithCancel(ctx)
	defer stop()
	if *stopWithStdin {
		go stopWhenClosed(streams.in, stop)
	}
	log.Info("the device link is ready", "local", link.LocalAddr().String(), "daemonSocket", *daemonSocket, "key", device.Key.Public())
	running := runningDevice{link: link, dir: dir, device: device, selected: selected, failures: failures}
	err = control.Serve(ctx, listener, running.verbs())
	log.Info("the device link stopped")
	return err
}

// runningDevice is what the verbs of a running device link read.
type runningDevice struct {
	link     *devicelink.Link
	dir      *statedir.Dir
	device   identity.Device
	selected *ports.Selection
	failures *ports.Failures
}

func (r runningDevice) verbs() map[string]control.Verb {
	return map[string]control.Verb{
		portTurnVerb: turnVerb(r.selected),
		offerVerb:    offer(r.link),
		"hub.fingerprint": func(context.Context, json.RawMessage) (any, error) {
			return r.device.Hub.HubFingerprint(), nil
		},
		"status": func(context.Context, json.RawMessage) (any, error) {
			path := r.link.Path()
			open, err := ports.List(r.dir)
			return deviceStatus{
				Role: "device", Local: r.link.LocalAddr().String(), PublicKey: r.device.Key.Public(),
				Path: string(path.Kind), LatencyMS: float64(path.Latency.Microseconds()) / 1000,
				OpenPorts: append([]uint16{}, open...), LocalFailures: r.failures.Last(), ExitPeers: r.link.ExitPeers(),
				OtherUserRefusals: r.link.OtherUserRefusals(),
			}, err
		},
	}
}

const (
	offerVerb  = "hub.offer"
	offerLimit = 10 * time.Second
)

type offeredHub struct {
	Address string `json:"address"`
}

// offer is the verb of a running device link for an address of its hub that the account holds (HMD-082).
func offer(link *devicelink.Link) control.Verb {
	return func(_ context.Context, args json.RawMessage) (any, error) {
		var request offeredHub
		if err := control.Arguments(args, &request); err != nil {
			return nil, err
		}
		err := link.Offer(request.Address)
		switch {
		case errors.Is(err, tunnel.ErrBadAddress):
			return nil, &control.Error{Code: "bad_address", Message: err.Error()}
		case errors.Is(err, devicelink.ErrOtherHub):
			return nil, &control.Error{Code: "other_hub", Message: err.Error()}
		}
		return nil, err
	}
}

// runHubAddress gives the device link of a state directory an address of its hub (HMD-082), whether the link
// runs or not. It reads the address from stdin: it holds a key, and others can read arguments (LNK-008).
func runHubAddress(ctx context.Context, args []string, streams stdio) error {
	flags, statePath := stateFlags("hub-address")
	if err := flags.Parse(args); err != nil || *statePath == "" || flags.NArg() != 0 {
		return errUsage
	}
	line, _ := bufio.NewReader(streams.in).ReadString('\n')
	text := strings.TrimSpace(line)
	ctx, cancel := context.WithTimeout(ctx, offerLimit)
	defer cancel()
	conn, err := statedir.Dial(ctx, *statePath, controlSocket)
	if err != nil {
		return keepWhileStopped(*statePath, text)
	}
	defer conn.Close()
	if deadline, ok := ctx.Deadline(); ok {
		_ = conn.SetDeadline(deadline)
	}
	return control.Call(conn, offerVerb, offeredHub{Address: text}, nil)
}

func keepWhileStopped(path, text string) error {
	address, err := tunnel.ParseAddress(text)
	if err != nil {
		return err
	}
	dir, err := statedir.Open(path)
	if err != nil {
		return err
	}
	defer dir.Close()
	device, err := identity.LoadDevice(dir)
	if err != nil {
		return err
	}
	if !address.SameHub(device.Hub) {
		return devicelink.ErrOtherHub
	}
	if kept, changed := device.WithNextHub(address); changed {
		return kept.Save(dir)
	}
	return nil
}
