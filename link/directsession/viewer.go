package directsession

import (
	"bufio"
	"context"
	"fmt"
	"io"
	"net"
	"strings"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
)

const (
	// directLimit is longer than the client waits (DRS-011), so that the client decides.
	directLimit = 10 * time.Second
	pingLimit   = time.Second
	pingPause   = 50 * time.Millisecond
	// clientLimit is how long the shown device waits for the request of the client (K4 Section 15.3).
	clientLimit = 30 * time.Second
)

// Viewer is the computer that shows the session of another device.
type Viewer struct {
	// Key is made for this session, and the hub gave it to the shown device.
	Key tunnel.PrivateKey
	// Relay is the relay of this computer's own hub. The shown device writes the address, and the viewer connects to no
	// relay that the device names.
	Relay tunnel.Relay
	// SameUser checks that a process of the OS user of the link holds the other end of a connection. Nil checks nothing.
	SameUser func(net.Conn) error
}

// Address writes the public key of v to out as one line, and reads the address that the hub got for it from in. An
// address is a secret, so no argument of a program holds it (LNK-008).
func (v Viewer) Address(in *bufio.Reader, out io.Writer) (tunnel.Address, error) {
	key, err := v.Key.Public().MarshalText()
	if err != nil {
		return tunnel.Address{}, err
	}
	if _, err := fmt.Fprintf(out, "%s\n", key); err != nil {
		return tunnel.Address{}, err
	}
	line, err := in.ReadSlice('\n')
	if err != nil {
		return tunnel.Address{}, ErrNoAddress
	}
	return tunnel.ParseAddress(strings.TrimSpace(string(line)))
}

// Connect opens the session at address. When the path is direct, it writes the loopback address of the session to out
// as one line, joins the first connection of the client to it, and returns when the session has ended. It returns
// ErrNoDirectPath when the way to the device stays on a relay: the client then goes through the hub (DRS-011).
func (v Viewer) Connect(ctx context.Context, address tunnel.Address, out io.Writer) error {
	address, err := address.Through(v.Relay)
	if err != nil {
		return err
	}
	device, err := tunnel.NewDevice(tunnel.DeviceConfig{Key: v.Key, Hub: address})
	if err != nil {
		return err
	}
	defer device.Close()
	starting, cancel := context.WithTimeout(ctx, directLimit)
	defer cancel()
	if !direct(starting, device) {
		return ErrNoDirectPath
	}
	far, err := device.Dial(starting, tunnel.SessionPort)
	if err != nil {
		return ErrNoDirectPath
	}
	defer far.Close()
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return err
	}
	defer listener.Close()
	if _, err := fmt.Fprintln(out, listener.Addr()); err != nil {
		return err
	}
	near, err := v.client(ctx, listener)
	if err != nil {
		return err
	}
	// The port stays taken until the session ends, or a program of another user could take it and look like the session.
	go refuse(listener)
	stop := context.AfterFunc(ctx, func() {
		near.Close()
		far.Close()
	})
	defer stop()
	tunnel.Join(near, far)
	return nil
}

// refuse closes each connection until the listener closes: a session has one client.
func refuse(listener net.Listener) {
	for {
		more, err := listener.Accept()
		if err != nil {
			return
		}
		more.Close()
	}
}

func direct(ctx context.Context, device *tunnel.Device) bool {
	for ctx.Err() == nil {
		ping, cancel := context.WithTimeout(ctx, pingLimit)
		path, err := device.Path(ping)
		cancel()
		if err == nil && path.Kind == tunnel.PathDirect {
			return true
		}
		select {
		case <-ctx.Done():
		case <-time.After(pingPause):
		}
	}
	return false
}

func (v Viewer) client(ctx context.Context, listener net.Listener) (net.Conn, error) {
	ctx, cancel := context.WithTimeout(ctx, clientLimit)
	defer cancel()
	stop := context.AfterFunc(ctx, func() { listener.Close() })
	defer stop()
	for {
		near, err := listener.Accept()
		if err != nil {
			return nil, ErrNoClient
		}
		if v.SameUser == nil || v.SameUser(near) == nil {
			return near, nil
		}
		near.Close()
	}
}
