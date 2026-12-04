package relaymove_test

import (
	"context"
	"fmt"
	"io"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"path/filepath"
	"sync"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/devicelink"
	"github.com/TheArctesian/anima/link/devices"
	"github.com/TheArctesian/anima/link/hublink"
	"github.com/TheArctesian/anima/link/identity"
	"github.com/TheArctesian/anima/link/relaymove"
	"github.com/TheArctesian/anima/link/statedir"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
)

const greeting = "the hub answers"

// saved is the identity that a device keeps.
type saved struct {
	mu     sync.Mutex
	device identity.Device
}

func (s *saved) save(device identity.Device) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.device = device
	return nil
}

func eventually(t *testing.T, what string, done func() bool) {
	t.Helper()
	for deadline := time.Now().Add(60 * time.Second); !done(); time.Sleep(100 * time.Millisecond) {
		if time.Now().After(deadline) {
			t.Fatalf("after 60 s: %s", what)
		}
	}
}

func answers(device *devicelink.Link) bool {
	client := &http.Client{Timeout: 5 * time.Second, Transport: &http.Transport{DisableKeepAlives: true}}
	response, err := client.Get("http://" + device.LocalAddr().String())
	if err != nil {
		return false
	}
	defer response.Body.Close()
	body, err := io.ReadAll(response.Body)
	return err == nil && string(body) == greeting
}

// liveHub is a hub link on test relays, with a real clock.
type liveHub struct {
	dir    *statedir.Dir
	list   *devices.Store
	mover  *relaymove.Mover
	target string
}

func newLiveHub(t *testing.T) liveHub {
	t.Helper()
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) { fmt.Fprint(w, greeting) }))
	t.Cleanup(server.Close)
	dir, err := statedir.Open(filepath.Join(t.TempDir(), "s"))
	must(t, err)
	t.Cleanup(func() { dir.Close() })
	list, err := devices.Open(dir, time.Now)
	must(t, err)
	mover := &relaymove.Mover{Dir: dir, Devices: list, Now: time.Now, Log: slog.New(slog.NewTextHandler(io.Discard, nil))}
	return liveHub{dir: dir, list: list, mover: mover, target: server.Listener.Addr().String()}
}

func (h liveHub) start(t *testing.T) *hublink.Link {
	t.Helper()
	hub, err := identity.LoadHub(h.dir)
	must(t, err)
	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()
	link, err := hublink.Start(ctx, hublink.Config{Identity: hub, Target: h.target, Devices: h.list})
	must(t, err)
	t.Cleanup(func() { link.Close() })
	must(t, h.mover.Landed())
	return link
}

func TestHMD080ADeviceThatReadTheNoticeReachesTheHubAfterTheSwitch(t *testing.T) {
	h := newLiveHub(t)
	must(t, h.mover.Given(testbed.StartRelay(t)))
	before := h.start(t)
	key := tunnel.NewPrivateKey()
	_, err := h.list.Permit(devices.Device{Key: key.Public(), Name: "laptop"})
	must(t, err)
	before.Close()

	// The service gives the hub a different relay: the link starts on its own relay and announces.
	must(t, h.mover.Given(testbed.StartRelay(t)))
	announcing := h.start(t)
	kept := &saved{}
	device, err := devicelink.Start(devicelink.Config{
		Identity: identity.Device{Key: key, Hub: announcing.Address()}, Listen: "127.0.0.1:0",
		Keepalive: 300 * time.Millisecond, AnswerLimit: time.Second, NoticeEvery: 1, Save: kept.save,
	})
	must(t, err)
	defer device.Close()
	eventually(t, "the device does not reach the hub on its first relay", func() bool { return answers(device) })
	eventually(t, "the hub did not record that the device read the notice", func() bool {
		return !h.list.All()[0].Notified.IsZero()
	})
	if h.list.All()[0].Connected.IsZero() {
		t.Error("the hub did not record that the device connected")
	}

	moved, err := h.mover.Check()
	must(t, err)
	if !moved {
		t.Fatal("the hub did not switch although its one device read the notice")
	}
	announcing.Close()
	after := h.start(t)
	if after.Address() == announcing.Address() {
		t.Fatal("the hub is not on a new relay")
	}

	eventually(t, "the device did not reach the hub after the switch", func() bool { return answers(device) })
	eventually(t, "the relay of before was not forgotten after a device answered", func() bool {
		_, err := h.mover.Check()
		must(t, err)
		hub, err := identity.LoadHub(h.dir)
		must(t, err)
		return hub.Move.Before.IsZero()
	})
	hub, err := identity.LoadHub(h.dir)
	must(t, err)
	var steps []string
	for _, event := range hub.Move.Events {
		steps = append(steps, event.Step)
	}
	if len(steps) != 2 || steps[0] != relaymove.Started || steps[1] != relaymove.Ended {
		t.Errorf("events = %v, want started and ended", steps)
	}
}
