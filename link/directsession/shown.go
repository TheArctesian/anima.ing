// Package directsession carries a remote display session from the shown device to the computer that shows it, with
// no hub between them (contracts/tunnel.md Section 15; DRS-008 to DRS-011). Shown is the side of the shown device,
// and Viewer the side of the other computer. The hub decides and records over the control stream.
//
// Nothing here logs an address, a key or a line of the control stream (LNK-008, LOG-007).
package directsession

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
)

// Errors of this package.
var (
	ErrNoGateway    = errors.New("directsession: this computer has no gateway program for a direct session")
	ErrNoRelay      = errors.New("directsession: the link of this computer has no relay yet")
	ErrNoDirectPath = errors.New("directsession: there is no direct path to the device")
	ErrNoAddress    = errors.New("directsession: the client gave no address of a session")
	ErrNoClient     = errors.New("directsession: the client did not open its connection")

	errRequest = errors.New("directsession: the request at the door is not valid")
)

const (
	startLimit = 15 * time.Second
	lineLimit  = 5 * time.Second
	// endLimit is how long the gateway program may take to release the held keys after the control stream closed.
	endLimit = 5 * time.Second
)

// Display opens a connection to a display server of this computer when the owner opened that port (HMD-049). The
// caller calls release when it has finished with the stream.
type Display func(ctx context.Context, port uint16) (stream net.Conn, release func(), err error)

// Shown shows this computer to other devices of the hub, each session in a tunnel and a process of its own.
type Shown struct {
	// Gateway is the path of the program `anima-gateway`, which draws the session.
	Gateway string
	// SameUser checks that a process of the OS user of the link holds the other end of a connection. Nil checks nothing.
	SameUser func(net.Conn) error
	// Log gets what the gateway program writes to its standard error. Nil keeps nothing.
	Log io.Writer
}

// Asked is a session that the hub asked for.
type Asked struct {
	// Viewer is the one key that may connect.
	Viewer  tunnel.DeviceKey
	Relay   tunnel.Relay
	Display Display
}

// InstalledGateway is the path at which an installation holds the gateway program: beside the program that runs.
func InstalledGateway() string {
	own, err := os.Executable()
	if err != nil {
		return ""
	}
	name := "anima-gateway"
	if runtime.GOOS == "windows" {
		name += ".exe"
	}
	return filepath.Join(filepath.Dir(own), name)
}

// Ready reports whether this computer has the gateway program. A nil Shown has none.
func (s *Shown) Ready() bool {
	if s == nil {
		return false
	}
	program, err := os.Stat(s.Gateway)
	return err == nil && program.Mode().IsRegular()
}

// Serve gives the session its address on the control stream and carries it to its end. The end of the control
// stream, of the gateway program or of ctx ends the session. Serve closes control.
func (s *Shown) Serve(ctx context.Context, asked Asked, control net.Conn) error {
	defer control.Close()
	if !s.Ready() {
		return ErrNoGateway
	}
	if asked.Relay.IsZero() {
		return ErrNoRelay
	}
	starting, cancel := context.WithTimeout(ctx, startLimit)
	defer cancel()
	own, err := tunnel.StartHub(starting, tunnel.HubConfig{
		Key: tunnel.NewPrivateKey(), PresharedKey: tunnel.NewPresharedKey(), Relay: asked.Relay,
		Admit:      func(key tunnel.DeviceKey) bool { return key == asked.Viewer },
		OneSession: true,
	})
	if err != nil {
		return err
	}
	defer own.Close()
	viewers, err := own.Listen(tunnel.SessionPort)
	if err != nil {
		return err
	}
	defer viewers.Close()
	door, err := openDoor(viewers, asked.Display, s.SameUser)
	if err != nil {
		return err
	}
	defer door.close()
	return s.run(ctx, door, own.Address(), control)
}

// run starts the gateway program, gives it the door and joins its standard input and output to the control stream.
func (s *Shown) run(ctx context.Context, door *door, address tunnel.Address, control net.Conn) error {
	program := exec.Command(s.Gateway, "direct")
	program.Env = []string{}
	program.Stdout, program.Stderr = control, s.Log
	orders, err := program.StdinPipe()
	if err != nil {
		return err
	}
	if err := program.Start(); err != nil {
		return fmt.Errorf("%w: %w", ErrNoGateway, err)
	}
	stop := context.AfterFunc(ctx, func() { control.Close() })
	defer stop()
	// The program says nothing before the viewer comes, and the viewer needs the address, so the offer is first.
	if err := sendLine(control, offer{Type: "offer", Address: address.Reveal()}); err != nil {
		control.Close()
	}
	go func() {
		if sendLine(orders, door.opening()) == nil {
			_, _ = io.Copy(orders, control)
		}
		orders.Close()
		time.AfterFunc(endLimit, func() { _ = program.Process.Kill() })
	}()
	err = program.Wait()
	// The hub hears of the end now. The door closes after this and waits up to drainLimit for a display that stays open.
	control.Close()
	return err
}

// offer is the first line of the control stream (K4 Section 15.2). It holds a secret (LNK-008).
type offer struct {
	Type    string `json:"type"`
	Address string `json:"address"`
}

func sendLine(to io.Writer, value any) error {
	line, err := json.Marshal(value)
	if err != nil {
		return err
	}
	_, err = to.Write(append(line, '\n'))
	return err
}
