package exit

import (
	"context"
	"encoding/base64"
	"errors"
	"fmt"
	"io"
	"net"
	"strings"
	"time"

	"github.com/TheArctesian/anima/link/identity"
	"github.com/TheArctesian/anima/link/statedir"
	"github.com/TheArctesian/anima/link/tunnel"
)

const exitPrefix = "anima-exit.1."

var errExit = errors.New("exit: check the pairing code, caller key and network")

// Offer shares this computer with one explicitly chosen device.
func Offer(ctx context.Context, value, relay string, out io.Writer) error {
	var err error
	var selected tunnel.Relay
	if relay != "" {
		selected, err = tunnel.OwnRelay(relay)
		if err != nil {
			return err
		}
	}
	return OfferOn(ctx, value, selected, out)
}

// OfferOn reuses the relay that the enrolled device already trusts.
func OfferOn(ctx context.Context, value string, relay tunnel.Relay, out io.Writer) error {
	cfg := tunnel.HubConfig{Relay: relay}
	var caller tunnel.DeviceKey
	if caller.UnmarshalText([]byte(value)) != nil || caller.IsZero() {
		return errExit
	}
	cfg.Admit = func(key tunnel.DeviceKey) bool { return key == caller }
	cfg.Key = tunnel.NewPrivateKey()
	cfg.PresharedKey = tunnel.NewPresharedKey()
	start, cancel := context.WithTimeout(ctx, 30*time.Second)
	defer cancel()
	hub, err := tunnel.StartExit(start, cfg, Internet)
	if err != nil {
		return errExit
	}
	defer hub.Close()
	lease, err := hub.Listen(449)
	if err != nil {
		return errExit
	}
	defer lease.Close()
	code := base64.RawURLEncoding.EncodeToString([]byte(hub.Address().Reveal()))
	if _, err := fmt.Fprintln(out, exitPrefix+code); err != nil {
		return err
	}
	waiting, stop := context.WithTimeout(ctx, 90*time.Second)
	defer stop()
	closePending := context.AfterFunc(waiting, func() { _ = lease.Close() })
	peer, err := lease.Accept()
	closePending()
	if err != nil {
		return errExit
	}
	defer peer.Close()
	stopPeer := context.AfterFunc(ctx, func() { _ = peer.Close() })
	defer stopPeer()
	var beat [1]byte
	for ctx.Err() == nil {
		_ = peer.SetDeadline(time.Now().Add(45 * time.Second))
		if _, err = io.ReadFull(peer, beat[:]); err != nil {
			return nil
		}
		if _, err = peer.Write(beat[:]); err != nil {
			return nil
		}
	}
	return nil
}

// Client holds a local pairing request.
type Client struct {
	State, Listen, Code string
	Stats, Lookup       bool
}

// Connect starts the proxy after the exit acknowledges this device.
func Connect(ctx context.Context, client Client, out io.Writer) error {
	text, ok := strings.CutPrefix(client.Code, exitPrefix)
	if !ok || client.State == "" {
		return errExit
	}
	raw, err := base64.RawURLEncoding.DecodeString(text)
	if err != nil {
		return errExit
	}
	address, err := tunnel.ParseAddress(string(raw))
	if err != nil {
		return errExit
	}
	dir, err := statedir.Beside(client.State)
	if err != nil {
		return errExit
	}
	defer dir.Close()
	saved, err := identity.LoadDevice(dir)
	if err != nil || saved.Hub.IsZero() {
		return errExit
	}
	device, err := tunnel.NewDevice(tunnel.DeviceConfig{Key: saved.Key, Hub: address})
	if err != nil {
		return errExit
	}
	defer device.Close()
	if err := device.Register(ctx); err != nil {
		return errExit
	}
	lease, err := device.Dial(ctx, 449)
	if err != nil {
		return errExit
	}
	defer lease.Close()
	ctx, cancel := context.WithCancel(ctx)
	defer cancel()
	go keepExit(ctx, cancel, lease)
	addr, err := net.ResolveTCPAddr("tcp", client.Listen)
	if err != nil || !addr.IP.IsLoopback() {
		return errExit
	}
	ln, err := net.ListenTCP("tcp", addr)
	if err != nil {
		return errExit
	}
	defer ln.Close()
	if _, err = fmt.Fprintln(out, ln.Addr()); err != nil {
		return err
	}
	if !client.Stats {
		return Serve(ctx, device, ln)
	}
	total := new(traffic)
	go total.report(ctx, device, out, client.Lookup)
	return serve(ctx, device, ln, total)
}

func keepExit(ctx context.Context, cancel context.CancelFunc, lease net.Conn) {
	defer cancel()
	ticker := time.NewTicker(10 * time.Second)
	defer ticker.Stop()
	for {
		_ = lease.SetDeadline(time.Now().Add(10 * time.Second))
		var beat [1]byte
		if _, err := lease.Write([]byte{1}); err != nil {
			return
		}
		if _, err := io.ReadFull(lease, beat[:]); err != nil {
			return
		}
		select {
		case <-ctx.Done():
			return
		case <-ticker.C:
		}
	}
}
