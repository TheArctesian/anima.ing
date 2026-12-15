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
	var cfg tunnel.HubConfig
	if relay != "" {
		cfg.Relay, err = tunnel.OwnRelay(relay)
		if err != nil {
			return err
		}
	}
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
	code := base64.RawURLEncoding.EncodeToString([]byte(hub.Address().Reveal()))
	if _, err := fmt.Fprintln(out, exitPrefix+code); err != nil {
		return err
	}
	<-ctx.Done()
	return nil
}

// Client holds a local pairing request.
type Client struct{ State, Listen, Code string }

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
	return Serve(ctx, device, ln)
}
