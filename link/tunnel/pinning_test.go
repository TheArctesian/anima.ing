package tunnel_test

// Each test pins a behaviour of the Tailcat library that the link relies on (UPSTREAM.md).

import (
	"context"
	"encoding/json"
	"errors"
	"io"
	"net"
	"net/http"
	"net/http/httptest"
	"sync/atomic"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
)

func register(device *tunnel.Device, limit time.Duration) error {
	ctx, cancel := context.WithTimeout(context.Background(), limit)
	defer cancel()
	return device.Register(ctx)
}

func TestPinARefusedDeviceGetsNoAnswerUntilItIsAdmitted(t *testing.T) {
	var permitted admission
	hub := startHub(t, newIdentity(t), permitted.admit)
	serveEcho(t, hub)
	key := tunnel.NewPrivateKey()
	device := newDevice(t, hub, key)

	if err := register(device, 3*time.Second); !errors.Is(err, context.DeadlineExceeded) {
		t.Fatalf("refused device: Register = %v, want a timeout with no answer", err)
	}
	if _, known := hub.Paths()[key.Public()]; known {
		t.Error("the hub lists a device that it refused")
	}

	permitted.Store(true)
	if err := register(device, 10*time.Second); err != nil {
		t.Fatalf("after the key was admitted: Register = %v", err)
	}
	echo(t, dial(t, device), "admitted while the hub runs")
}

func TestPinTheHubKnowsTheKeyOfEachStream(t *testing.T) {
	hub := startHub(t, newIdentity(t), admitAll)
	ln, err := hub.Listen(echoPort)
	if err != nil {
		t.Fatal(err)
	}
	defer ln.Close()

	for range 2 {
		key := tunnel.NewPrivateKey()
		device := newDevice(t, hub, key)
		go func() {
			ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
			defer cancel()
			if _, err := device.Dial(ctx, echoPort); err != nil {
				t.Errorf("Dial: %v", err)
			}
		}()
		stream, err := ln.Accept()
		if err != nil {
			t.Fatal(err)
		}
		got, ok := hub.DeviceOf(stream.RemoteAddr())
		stream.Close()
		if !ok || got != key.Public() {
			t.Errorf("the hub names device %s for the stream (known: %v), want %s", got.Fingerprint(), ok, key.Public().Fingerprint())
		}
	}
}

// readOneLineThenClose does what a device does on the notice port.
func readOneLineThenClose(device *tunnel.Device) error {
	ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
	defer cancel()
	stream, err := device.Dial(ctx, echoPort)
	if err != nil {
		return err
	}
	_, err = io.ReadFull(stream, make([]byte, len("notice")))
	return errors.Join(err, stream.Close())
}

func TestPinAStreamThatTheDeviceClosesEndsOnTheHub(t *testing.T) {
	hub := startHub(t, newIdentity(t), admitAll)
	ln, err := hub.Listen(echoPort)
	if err != nil {
		t.Fatal(err)
	}
	defer ln.Close()
	device := newDevice(t, hub, tunnel.NewPrivateKey())
	closed := make(chan error, 1)
	go func() { closed <- readOneLineThenClose(device) }()
	stream, err := ln.Accept()
	if err != nil {
		t.Fatal(err)
	}
	defer stream.Close()
	if err := stream.SetDeadline(time.Now().Add(10 * time.Second)); err != nil {
		t.Fatal(err)
	}
	if _, err := stream.Write([]byte("notice")); err != nil {
		t.Fatal(err)
	}

	if _, err := io.Copy(io.Discard, stream); err != nil {
		t.Errorf("after the device closed the stream the hub got %v, want an end of stream", err)
	}
	if err := <-closed; err != nil {
		t.Fatal(err)
	}
}

func TestPinDisconnectStopsTrafficButLeavesTheStreamOpen(t *testing.T) {
	var permitted admission
	permitted.Store(true)
	hub := startHub(t, newIdentity(t), permitted.admit)
	serveEcho(t, hub)
	key := tunnel.NewPrivateKey()
	stream := dial(t, newDevice(t, hub, key))
	echo(t, stream, "before")

	permitted.Store(false)
	if !hub.Disconnect(key.Public()) {
		t.Fatal("Disconnect = false for a connected device")
	}
	if hub.Disconnect(key.Public()) {
		t.Error("a second Disconnect = true")
	}

	if err := stream.SetDeadline(time.Now().Add(2 * time.Second)); err != nil {
		t.Fatal(err)
	}
	if _, err := stream.Write([]byte("after")); err != nil {
		t.Fatalf("write after Disconnect: %v", err)
	}
	_, err := stream.Read(make([]byte, 5))
	var timeout net.Error
	if !errors.As(err, &timeout) || !timeout.Timeout() {
		t.Errorf("read after Disconnect = %v, want a timeout: the library stops traffic and does not close the stream", err)
	}
}

func TestPinTheAddressIsTheSameAfterARestartFromSavedState(t *testing.T) {
	id := newIdentity(t)
	first := startHub(t, id, admitAll)
	address := first.Address()

	keyText, pskText := id.key.Reveal(), id.psk.Reveal()
	relayText, err := json.Marshal(first.Relay())
	if err != nil {
		t.Fatal(err)
	}
	first.Close()
	var saved struct {
		Key   tunnel.PrivateKey
		PSK   tunnel.PresharedKey
		Relay tunnel.Relay
	}
	if saved.Key, err = tunnel.ParsePrivateKey(keyText); err != nil {
		t.Fatal(err)
	}
	if saved.PSK, err = tunnel.ParsePresharedKey(pskText); err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(relayText, &saved.Relay); err != nil {
		t.Fatal(err)
	}

	second := startHub(t, identity{saved.Key, saved.PSK, saved.Relay}, admitAll)
	if second.Address() != address {
		t.Error("the address changed after a restart with the saved key, pre-shared key and relay")
	}

	other := startHub(t, identity{saved.Key, tunnel.NewPresharedKey(), saved.Relay}, admitAll)
	if other.Address() == address {
		t.Error("a different pre-shared key gave the same address")
	}
}

func TestPinAHubThatIsGivenARelayFetchesNoRelayMap(t *testing.T) {
	var asked atomic.Int32
	relayMap := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {
		asked.Add(1)
		http.Error(w, "no map", http.StatusInternalServerError)
	}))
	defer relayMap.Close()
	id := newIdentity(t)
	ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
	defer cancel()

	hub, err := tunnel.StartHub(ctx, tunnel.HubConfig{
		Key: id.key, PresharedKey: id.psk, Relay: id.relay, RelayMapURL: relayMap.URL, Admit: admitAll,
	})
	if err != nil {
		t.Fatalf("StartHub: %v", err)
	}
	defer hub.Close()
	serveEcho(t, hub)
	echo(t, dial(t, newDevice(t, hub, tunnel.NewPrivateKey())), "over the given relay")

	if count := asked.Load(); count != 0 {
		t.Errorf("the relay map was fetched %d times", count)
	}
}

func TestPinTheSecondNodeCarriesTheHubWhenTheFirstIsStopped(t *testing.T) {
	relay, stopFirst := testbed.StartTwoNodeRelay(t)
	stopFirst()
	hub := startHub(t, identity{tunnel.NewPrivateKey(), tunnel.NewPresharedKey(), relay}, admitAll)
	serveEcho(t, hub)
	echo(t, dial(t, newDevice(t, hub, tunnel.NewPrivateKey())), "through the second node")
}

func TestPinTheSecondNodeTakesOverFromAFirstNodeThatStops(t *testing.T) {
	relay, stopFirst := testbed.StartTwoNodeRelay(t)
	hub := startHub(t, identity{tunnel.NewPrivateKey(), tunnel.NewPresharedKey(), relay}, admitAll)
	serveEcho(t, hub)
	address := hub.Address()
	echo(t, dial(t, newDevice(t, hub, tunnel.NewPrivateKey())), "through the first node")

	stopFirst()

	after := newDevice(t, hub, tunnel.NewPrivateKey())
	if err := register(after, 30*time.Second); err != nil {
		t.Fatalf("a device after the first node stopped: Register = %v", err)
	}
	echo(t, dial(t, after), "through the second node")
	if hub.Address() != address {
		t.Error("the address changed when a node stopped")
	}
}

func TestPinAHubOnTwoNodesKeepsItsAddressAfterARestart(t *testing.T) {
	relay, _ := testbed.StartTwoNodeRelay(t)
	id := identity{tunnel.NewPrivateKey(), tunnel.NewPresharedKey(), relay}
	first := startHub(t, id, admitAll)
	address := first.Address()
	first.Close()
	saved, err := json.Marshal(first.Relay())
	if err != nil {
		t.Fatal(err)
	}
	id.relay = tunnel.Relay{}
	if err := json.Unmarshal(saved, &id.relay); err != nil {
		t.Fatal(err)
	}

	second := startHub(t, id, admitAll)

	if second.Address() != address || tunnel.AddressOn(id.key, id.psk, relay) != address {
		t.Error("a hub on a relay of two nodes did not keep its address")
	}
	one, _ := testbed.StartTwoNodeRelay(t)
	if tunnel.AddressOn(id.key, id.psk, one) == address {
		t.Error("an address does not name the nodes of its relay")
	}
}
