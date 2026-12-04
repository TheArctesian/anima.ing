package relaykeys_test

import (
	"context"
	"fmt"
	"io"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"sync"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/devicelink"
	"github.com/TheArctesian/anima/link/devices"
	"github.com/TheArctesian/anima/link/hublink"
	"github.com/TheArctesian/anima/link/identity"
	"github.com/TheArctesian/anima/link/invites"
	"github.com/TheArctesian/anima/link/relaykeys"
	"github.com/TheArctesian/anima/link/statedir"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
)

type site struct {
	controller *controller
	clock      *clock
	devices    *devices.Store
	invites    *invites.Store
	link       *hublink.Link
	log        *output
}

// startSite starts a hub link on a relay that admits only what the controller took.
func startSite(t *testing.T) site {
	t.Helper()
	s := site{controller: &controller{early: map[tunnel.DeviceKey]bool{}}, clock: &clock{now: time.Date(2026, 12, 3, 12, 0, 0, 0, time.UTC)}, log: &output{}}
	serving = s.controller
	dir, err := statedir.Open(filepath.Join(t.TempDir(), "s"))
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { dir.Close() })
	if s.devices, err = devices.Open(dir, s.clock.Now); err != nil {
		t.Fatal(err)
	}
	if s.invites, err = invites.Open(dir); err != nil {
		t.Fatal(err)
	}
	s.controller.saved = s.devices.Permits
	tokenFile := filepath.Join(t.TempDir(), "token")
	if err := os.WriteFile(tokenFile, []byte(hubToken+"\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	to, err := relaykeys.NewController(controllerURL, tokenFile)
	if err != nil {
		t.Fatal(err)
	}
	hub := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) { fmt.Fprint(w, greeting) }))
	t.Cleanup(hub.Close)
	s.link, err = hublink.Start(t.Context(), hublink.Config{
		Identity: identity.Hub{
			Key: tunnel.NewPrivateKey(), PresharedKey: tunnel.NewPresharedKey(),
			Relay: testbed.StartVerifyingRelay(t, s.controller.admits),
		},
		Target: hub.Listener.Addr().String(), Devices: s.devices, Invites: s.invites, Controller: to,
		Now: s.clock.Now, Sweep: 200 * time.Millisecond, Log: slog.New(slog.NewTextHandler(s.log, nil)),
	})
	if err != nil {
		t.Fatalf("the hub link did not start on a relay that checks keys: %v", err)
	}
	t.Cleanup(func() { s.link.Close() })
	return s
}

func (s site) invite(t *testing.T) invites.Invite {
	t.Helper()
	invite, _, err := s.link.Invite(t.Context(), "laptop")
	if err != nil {
		t.Fatal(err)
	}
	return invite
}

func join(t *testing.T, invite invites.Invite) (identity.Device, error) {
	ctx, cancel := context.WithTimeout(t.Context(), 30*time.Second)
	defer cancel()
	return devicelink.Join(ctx, invite, identity.Device{Key: tunnel.NewPrivateKey()}, "laptop")
}

type running struct {
	link *devicelink.Link
	mu   sync.Mutex
	kept identity.Device
}

func (r *running) save(device identity.Device) error {
	r.mu.Lock()
	defer r.mu.Unlock()
	r.kept = device
	return nil
}

func (r *running) saved() identity.Device {
	r.mu.Lock()
	defer r.mu.Unlock()
	return r.kept
}

// joined is a device that joined with a new invite and runs.
func (s site) joined(t *testing.T) *running {
	t.Helper()
	device, err := join(t, s.invite(t))
	if err != nil {
		t.Fatalf("the join: %v", err)
	}
	if !s.controller.toldFirst(device.Key.Public()) {
		t.Error("the hub saved the device before the controller held its key")
	}
	r := &running{kept: device}
	r.link, err = devicelink.Start(devicelink.Config{
		Identity: device, Listen: "127.0.0.1:0", Keepalive: 300 * time.Millisecond, Save: r.save, Now: s.clock.Now,
	})
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { r.link.Close() })
	r.reaches(t)
	return r
}

func (r *running) reaches(t *testing.T) {
	t.Helper()
	client := &http.Client{Timeout: 5 * time.Second, Transport: &http.Transport{DisableKeepAlives: true}}
	eventually(t, "the device reaches the hub", func() bool {
		response, err := client.Get("http://" + r.link.LocalAddr().String())
		if err != nil {
			return false
		}
		defer response.Body.Close()
		body, err := io.ReadAll(response.Body)
		return err == nil && string(body) == greeting
	})
}

func eventually(t *testing.T, what string, done func() bool) {
	t.Helper()
	for deadline := time.Now().Add(40 * time.Second); !done(); time.Sleep(100 * time.Millisecond) {
		if time.Now().After(deadline) {
			t.Fatalf("it did not happen: %s", what)
		}
	}
}
