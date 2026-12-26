package directsession_test

import (
	"context"
	"errors"
	"io"
	"net"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/directsession"
	"github.com/TheArctesian/anima/link/directsession/testgateway"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
)

// endsWithRelease reads the last bytes of the session at the display: the held keys go up before it closes.
func endsWithRelease(t *testing.T, display net.Conn) {
	t.Helper()
	_ = display.SetReadDeadline(time.Now().Add(atOnce))
	last, err := io.ReadAll(display)
	if err != nil || string(last) != testgateway.Release {
		t.Fatalf("the display got %q (%v) at the end, want %q and the close", last, err, testgateway.Release)
	}
}

func closes(t *testing.T, stream net.Conn, what string) {
	t.Helper()
	_ = stream.SetReadDeadline(time.Now().Add(atOnce))
	if _, err := io.Copy(io.Discard, stream); errors.Is(err, os.ErrDeadlineExceeded) {
		t.Fatalf("%s is still open %s after the end", what, atOnce)
	}
}

func TestDRS008ASessionGoesFromDeviceToDevice(t *testing.T) {
	device, client, display := session(t)
	carries(t, client, display, "a key goes down")
	carries(t, display, client, strings.Repeat("a picture ", 20_000))
	client.Close()
	device.says(t, testgateway.Ended)
	endsWithRelease(t, display)
	closes(t, device.control, "the control stream")
}

func TestDRS009TheEndOfTheControlStreamEndsTheSession(t *testing.T) {
	device, client, display := session(t)
	device.control.Close()
	endsWithRelease(t, display)
	closes(t, client, "the connection of the client")
	within(t, atOnce, "end of the device's part", device.ended)
}

func TestDRS009TheStopOfTheLinkReleasesTheHeldKeys(t *testing.T) {
	device, client, display := session(t)
	device.stop()
	endsWithRelease(t, display)
	closes(t, client, "the connection of the client")
}

func TestDRS009OnlyTheKeyOfTheHubConnects(t *testing.T) {
	key := tunnel.NewPrivateKey()
	device := show(t, key.Public())
	ctx, cancel := context.WithTimeout(t.Context(), 3*time.Second)
	defer cancel()
	var out strings.Builder
	err := directsession.Viewer{Key: tunnel.NewPrivateKey()}.Connect(ctx, device.address, &out)
	if !errors.Is(err, directsession.ErrNoDirectPath) || out.Len() != 0 {
		t.Fatalf("another key: %v and %q, want no path", err, out.String())
	}
	view(t, key, device.address)
	device.says(t, testgateway.Redeem)
}

func TestDRS009ASessionHasOneStream(t *testing.T) {
	key := tunnel.NewPrivateKey()
	device := show(t, key.Public())
	viewer, err := tunnel.NewDevice(tunnel.DeviceConfig{Key: key, Hub: device.address})
	if err != nil {
		t.Fatal(err)
	}
	defer viewer.Close()
	ctx, cancel := context.WithTimeout(t.Context(), limit)
	defer cancel()
	first, err := viewer.Dial(ctx, tunnel.SessionPort)
	if err != nil {
		t.Fatal(err)
	}
	defer first.Close()
	device.says(t, testgateway.Redeem)
	for _, port := range []uint16{tunnel.SessionPort, tunnel.HubPort, displayPort} {
		if second, err := viewer.Dial(ctx, port); err == nil {
			second.Close()
			t.Errorf("a second stream, to port %d, was accepted", port)
		}
	}
}

func TestHMD049AClosedPortIsNotOpened(t *testing.T) {
	key := tunnel.NewPrivateKey()
	device := show(t, key.Public())
	client, _ := view(t, key, device.address)
	device.says(t, testgateway.Redeem)
	device.open(t, testgateway.Open{Port: displayPort + 1})
	device.says(t, testgateway.Closed)
	closes(t, client, "the connection of the client")
}

func TestTheDoorOpensOnlyWithItsSecret(t *testing.T) {
	key := tunnel.NewPrivateKey()
	device := show(t, key.Public())
	view(t, key, device.address)
	device.says(t, testgateway.Redeem)
	device.open(t, testgateway.Open{Port: displayPort, Secret: strings.Repeat("0", 64)})
	device.says(t, testgateway.Closed)
	if len(device.displays) != 0 {
		t.Error("the display was opened for a program that does not know the secret")
	}
}

func TestTRL037TheDoorRefusesAnotherUser(t *testing.T) {
	program, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	device := showWith(t, tunnel.NewPrivateKey().Public(), &directsession.Shown{
		Gateway: program, SameUser: func(net.Conn) error { return net.ErrClosed },
	})
	within(t, atOnce, "end of a session whose program got no connection", device.ended)
}

func TestAComputerWithNoGatewayShowsNoSession(t *testing.T) {
	var none *directsession.Shown
	missing := &directsession.Shown{Gateway: filepath.Join(t.TempDir(), "anima-gateway")}
	if none.Ready() || missing.Ready() {
		t.Error("a computer with no gateway program says that it is ready")
	}
	_, control := ends(t)
	if err := missing.Serve(t.Context(), directsession.Asked{}, control); !errors.Is(err, directsession.ErrNoGateway) {
		t.Errorf("Serve gave %v, want ErrNoGateway", err)
	}
}

func TestDRS011ARelayedPathIsNoDirectSession(t *testing.T) {
	testbed.ForceRelay(t)
	key := tunnel.NewPrivateKey()
	device := show(t, key.Public())
	ctx, cancel := context.WithTimeout(t.Context(), 3*time.Second)
	defer cancel()
	var out strings.Builder
	if err := (directsession.Viewer{Key: key}).Connect(ctx, device.address, &out); !errors.Is(err, directsession.ErrNoDirectPath) {
		t.Fatalf("Connect gave %v, want ErrNoDirectPath", err)
	}
	if out.Len() != 0 {
		t.Errorf("the viewer gave the client an address on a relayed path")
	}
}
