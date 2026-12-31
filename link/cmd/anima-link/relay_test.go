package main

import (
	"bytes"
	"context"
	"encoding/json"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/identity"
	"github.com/TheArctesian/anima/link/statedir"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
)

func savedHub(t *testing.T, state string) identity.Hub {
	t.Helper()
	dir, err := statedir.Open(state)
	if err != nil {
		t.Fatal(err)
	}
	defer dir.Close()
	hub, err := identity.LoadHub(dir)
	if err != nil {
		t.Fatal(err)
	}
	return hub
}

func TestLNK007AHubOnARelayThatRefusesItSaysSoAndStops(t *testing.T) {
	state := stateDir(t)
	dir, err := statedir.Open(state)
	if err != nil {
		t.Fatal(err)
	}
	hub, _ := identity.LoadHub(dir)
	hub.Relay = testbed.StartRefusingRelay(t)
	if err := hub.Save(dir); err != nil {
		t.Fatal(err)
	}
	dir.Close()

	var stderr output
	ctx, cancel := context.WithTimeout(context.Background(), 60*time.Second) // a hub that starts anyway must not hang the test
	defer cancel()
	code := run(ctx, []string{"hub", "-state", state, "-target", "127.0.0.1:9"}, stdio{strings.NewReader(""), io.Discard, &stderr})
	if code != 1 || !strings.Contains(stderr.String(), "relay does not carry") {
		t.Errorf("exit %d, %q; want a failed start that names the relay as the cause", code, stderr.String())
	}
}

func TestLNK007TheOperatorChangesTheRelayInTwoSteps(t *testing.T) {
	hub := startHub(t)
	before := relayNow(t, hub)

	if text, code := hub.ctl(t, "relay.switch"); code != 1 || !strings.Contains(text, "relay.announce first") {
		t.Errorf("relay.switch with nothing announced: %q, exit %d", text, code)
	}
	if text, code := hub.ctl(t, "relay.announce", `{"relay":"not a host"}`); code != 1 || !strings.Contains(text, "host name") {
		t.Errorf("relay.announce of a bad name: %q, exit %d", text, code)
	}
	const nodes = "relay.example.org:8443,relay2.example.org"
	if text, code := hub.ctl(t, "relay.announce", `{"relay":"`+nodes+`"}`); code != 0 || !strings.Contains(text, `"next":"relay.example.org"`) {
		t.Fatalf("relay.announce: %q, exit %d", text, code)
	}
	checkTheShownAnnounce(t, hub, before)

	if text, code := hub.ctl(t, "relay.switch"); code != 0 || !strings.Contains(text, `"relay":"relay.example.org"`) {
		t.Fatalf("relay.switch: %q, exit %d", text, code)
	}
	select {
	case <-hub.exited:
	case <-time.After(10 * time.Second):
		t.Fatal("the hub link still runs 10 s after relay.switch; it must stop, to start again on the new relay")
	}
	after := savedHub(t, hub.state)
	announced, err := tunnel.OwnRelay(nodes)
	if err != nil || !after.Relay.SameAs(announced) || !after.NextRelay.IsZero() {
		t.Errorf("saved relay = %q, next set: %v; want the announced relay with both nodes", after.Relay.Name(), !after.NextRelay.IsZero())
	}

	checkTheWayBackFromABadRelay(t, hub.state)
}

// checkTheShownAnnounce reads relay.show after an announce: the hub is still on its relay, which is of a map,
// and the announced one is the operator's, each with its nodes in order (HMD-083).
func checkTheShownAnnounce(t *testing.T, hub runningHub, before string) {
	t.Helper()
	text, _ := hub.ctl(t, "relay.show")
	for _, said := range []string{
		`"relay":"` + before + `"`, `"kind":"shared"`, `"nodes":["127.0.0.1:`,
		`"next":"relay.example.org"`, `"nextKind":"own"`, `"nextNodes":["relay.example.org:8443","relay2.example.org"]`,
	} {
		if !strings.Contains(text, said) {
			t.Errorf("relay.show after the announce = %s; want %s", text, said)
		}
	}
}

func relayNow(t *testing.T, hub runningHub) string {
	t.Helper()
	text, _ := hub.ctl(t, "relay.show")
	name := strings.TrimPrefix(strings.TrimSpace(text), `{"relay":"`)
	return strings.TrimSuffix(name, `"}`)
}

func TestHMD079AStartWithADifferentRelayStartsOnTheSavedRelayAndAnnounces(t *testing.T) {
	state := stateDir(t)
	seedRelay(t, state)
	saved := savedHub(t, state).Relay.Name()

	hub := startHubInFrontOf(t, state, fakeHub(t), "-relay", "other.example.org")

	text, code := hub.ctl(t, "relay.show")
	for _, want := range []string{`"relay":"` + saved + `"`, `"next":"other.example.org"`, `"since":"`, `"step":"started"`} {
		if code != 0 || !strings.Contains(text, want) {
			t.Errorf("relay.show = %s, exit %d; want %s", text, code, want)
		}
	}
	if !strings.Contains(hub.log.String(), "a relay move started") {
		t.Errorf("the log does not say that a move started: %s", hub.log)
	}
}

// announcedMove gives a new hub a move to next that is due at its first check, because it has no device.
func announcedMove(t *testing.T, next tunnel.Relay) (state string) {
	t.Helper()
	state = stateDir(t)
	seedRelay(t, state)
	dir, err := statedir.Open(state)
	if err != nil {
		t.Fatal(err)
	}
	defer dir.Close()
	hub, err := identity.LoadHub(dir)
	if err != nil {
		t.Fatal(err)
	}
	hub.NextRelay, hub.Move.Announced = next, time.Now().UTC()
	if err := hub.Save(dir); err != nil {
		t.Fatal(err)
	}
	return state
}

// moveSoon runs one hub link with short waits until its log holds the line, then stops it.
func moveSoon(t *testing.T, state, line string) (shown, log string) {
	t.Helper()
	check, pause := moveCheck, retryPause
	moveCheck, retryPause = 100*time.Millisecond, 50*time.Millisecond
	hub := startHubOn(t, state)
	defer func() {
		hub.stdin.Close()
		<-hub.exited
		moveCheck, retryPause = check, pause
	}()
	for deadline := time.Now().Add(90 * time.Second); !strings.Contains(hub.log.String(), line); time.Sleep(50 * time.Millisecond) {
		if time.Now().After(deadline) {
			t.Fatalf("no %q in the log: %s", line, hub.log)
		}
	}
	for deadline := time.Now().Add(20 * time.Second); ; time.Sleep(50 * time.Millisecond) {
		if text, code := hub.ctl(t, "relay.show"); code == 0 {
			return text, hub.log.String()
		}
		if time.Now().After(deadline) {
			t.Fatalf("the hub link does not answer after the move: %s", hub.log)
		}
	}
}

func TestHMD080AHubStartsAgainOnTheNewRelayWhenItsMoveIsDue(t *testing.T) {
	next := testbed.StartRelay(t)
	state := announcedMove(t, next)

	moveSoon(t, state, "the relay move ended")

	hub := savedHub(t, state)
	if !hub.Relay.SameAs(next) || !hub.NextRelay.IsZero() {
		t.Errorf("saved relay = %q, want the announced one", hub.Relay.Name())
	}
}

func TestHMD081ANewRelayThatRefusesTheHubTakesItBack(t *testing.T) {
	refusing := testbed.StartRefusingRelay(t)
	state := announcedMove(t, refusing)
	before := savedHub(t, state).Relay

	shown, log := moveSoon(t, state, "the hub went back to its relay of before")

	if !strings.Contains(shown, `"step":"went_back"`) || strings.Contains(shown, `"next"`) {
		t.Errorf("relay.show after the way back = %s", shown)
	}
	if hub := savedHub(t, state); !hub.Relay.SameAs(before) {
		t.Errorf("saved relay = %q, want the relay of before", hub.Relay.Name())
	}
	if tries := strings.Count(log, "tries again"); tries != 2 {
		t.Errorf("%d tries again before the way back, want 2: %s", tries, log)
	}
	for _, secret := range secretsOf(t, state) {
		if strings.Contains(log, secret) {
			t.Error("the log of a move holds a secret of the hub")
		}
	}
}

func checkTheWayBackFromABadRelay(t *testing.T, state string) {
	t.Helper()
	// The hub cannot start on a bad relay, so no verb can run: the operator replaces the relay at start.
	var stderr output
	args := []string{"hub", "-state", state, "-target", "127.0.0.1:9", "-relay", "back.example.org"}
	if code := run(context.Background(), args, stdio{strings.NewReader(""), io.Discard, &stderr}); code != 1 || !strings.Contains(stderr.String(), "-replace-relay") {
		t.Errorf("-relay on a hub that has a relay: exit %d, %q; want a refusal that names -replace-relay", code, stderr.String())
	}
	ctx, cancel := context.WithTimeout(context.Background(), 2*time.Second)
	defer cancel()
	run(ctx, append(args, "-replace-relay"), stdio{strings.NewReader(""), io.Discard, &stderr})
	if got := savedHub(t, state).Relay.Name(); got != "back.example.org" {
		t.Errorf("saved relay after -replace-relay = %q, want the replaced relay", got)
	}
}

func TestHMD082HubAddressGivesTheDeviceLinkTheNewAddressOfItsHubOnly(t *testing.T) {
	// Two addresses of one hub: it starts, stops, and starts again on another relay.
	first := startHub(t)
	other := first.address(t)
	first.stdin.Close()
	<-first.exited
	seedRelay(t, first.state)
	hub := startHubOn(t, first.state)
	foreign := startHub(t).address(t)
	state, _ := startDevice(t, hub)

	offer := func(address string) (string, int) {
		var out, errs output
		code := run(context.Background(), []string{"hub-address", "-state", state}, stdio{strings.NewReader(address + "\n"), &out, &errs})
		return out.String() + errs.String(), code
	}
	saved := func() string {
		text, err := os.ReadFile(filepath.Join(state, "device.json"))
		if err != nil {
			t.Fatal(err)
		}
		return string(text)
	}
	if text, code := offer(foreign); code != 1 || strings.Contains(text, foreign) || strings.Contains(saved(), foreign) {
		t.Errorf("an address of another hub: exit %d; it must be refused, not saved and not printed", code)
	}
	if text, code := offer(other); code != 0 || strings.Contains(text, other) {
		t.Fatalf("an address of the device's hub: exit %d; it must be taken and not printed", code)
	}
	for deadline := time.Now().Add(30 * time.Second); !strings.Contains(saved(), other); time.Sleep(100 * time.Millisecond) {
		if time.Now().After(deadline) {
			t.Fatal("the running device link did not keep the address")
		}
	}
}

func TestLNK006TheOperatorSeesThePathOfEachDevice(t *testing.T) {
	hub := startHub(t)
	_, local := startDevice(t, hub)
	if _, err := (&http.Client{Timeout: 30 * time.Second}).Get("http://" + local); err != nil {
		t.Fatal(err)
	}
	deadline := time.Now().Add(30 * time.Second)
	for {
		listed, _ := hub.ctl(t, "devices.list")
		var devices []struct {
			Path           string
			Sent, Received int64
			Handshake      *time.Time
		}
		if err := json.Unmarshal([]byte(listed), &devices); err != nil || len(devices) != 1 {
			t.Fatalf("devices.list = %s (%v), want one device", listed, err)
		}
		// LNK-019: the list also gives the bytes of the device and its last handshake.
		if device := devices[0]; device.Path == "direct" && device.Sent > 0 && device.Received > 0 && device.Handshake != nil {
			return
		}
		if time.Now().After(deadline) {
			t.Fatalf("devices.list = %s, want a direct path, bytes and a handshake for the connected device", listed)
		}
		time.Sleep(200 * time.Millisecond)
	}
}

func TestHMD094TheTwoRelayKeyOptionsAreGivenTogether(t *testing.T) {
	for _, one := range [][]string{{"-relay-keys", "https://controller.example"}, {"-relay-keys-token-file", "/nowhere/token"}} {
		var stderr bytes.Buffer
		args := append([]string{"hub", "-state", stateDir(t), "-target", "127.0.0.1:1"}, one...)
		if code := run(t.Context(), args, stdio{strings.NewReader(""), io.Discard, &stderr}); code != 1 || !strings.Contains(stderr.String(), "given together") {
			t.Errorf("run with only %s: code %d, %q", one[0], code, stderr.String())
		}
	}
}
