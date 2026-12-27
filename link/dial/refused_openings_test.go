package dial_test

// The openings that the device refuses or closes: a managed opening that is off, a port or a permit that is
// withdrawn while its stream is open, and the port of an application that no owner can open.

import (
	"context"
	"errors"
	"io"
	"net"
	"net/netip"
	"path/filepath"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/dial"
	"github.com/TheArctesian/anima/link/ports"
	"github.com/TheArctesian/anima/link/statedir"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/workspaceauth"
	"github.com/TheArctesian/anima/link/workspacepreview"
)

type disabledOpening struct {
	name string
	env  string
	open func(ctx context.Context, b *bench, port int) (net.Conn, func(), error)
}

var disabledOpenings = []disabledOpening{
	{"workspace preview", "ANIMA_MANAGED_PREVIEWS", func(ctx context.Context, b *bench, port int) (net.Conn, func(), error) {
		now := time.Now()
		return b.desk.OpenPreview(ctx, theDevice, workspacepreview.Open{
			Binding: workspacepreview.Binding{
				Endpoint:   "11111111-1111-4111-8111-111111111111",
				Principal:  "22222222-2222-4222-8222-222222222222",
				Grant:      "33333333-3333-4333-8333-333333333333",
				Workspace:  "44444444-4444-4444-8444-444444444444",
				Generation: 2,
				Port:       uint16(port),
				ExpiresAt:  uint64(now.Add(time.Minute).Unix()),
			},
			ValidUntil: now.Add(10 * time.Second),
		}, b.ask)
	}},
	{"provider login", "ANIMA_MANAGED_PROVIDER_LOGIN", func(ctx context.Context, b *bench, _ int) (net.Conn, func(), error) {
		now := time.Now()
		return b.desk.OpenProvider(ctx, theDevice, workspaceauth.Login{
			Session:    "11111111-1111-4111-8111-111111111111",
			Principal:  "22222222-2222-4222-8222-222222222222",
			Workspace:  "33333333-3333-4333-8333-333333333333",
			Generation: 2,
			Provider:   "codex",
			ValidUntil: now.Add(10 * time.Second),
			ExpiresAt:  now.Add(time.Minute),
		}, b.ask)
	}},
}

func (c disabledOpening) requireRefused(t *testing.T) {
	t.Helper()
	t.Setenv(c.env, "0")
	port, connections := echo(t)
	var hostPolicyCalls atomic.Int32
	b := newBench(t, func(uint16) bool {
		hostPolicyCalls.Add(1)
		return true
	})
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	stream, release, err := c.open(ctx, b, port)
	if release != nil {
		defer release()
	}
	if stream != nil {
		stream.Close()
		t.Fatal("disabled opening returned a stream")
	}
	if !errors.Is(err, dial.ErrRefused) {
		t.Fatalf("want refusal, got %v", err)
	}
	if hostPolicyCalls.Load() != 0 || connections.Load() != 0 {
		t.Fatal("disabled opening consulted or connected to the host port")
	}
}

func TestDisabledManagedOpeningsAreRefusedWithoutHostPortAccess(t *testing.T) {
	for _, c := range disabledOpenings {
		t.Run(c.name, c.requireRefused)
	}
}

func TestTurningOffOnePortClosesItsLiveStreamEvenAfterRapidReenable(t *testing.T) {
	dir, err := statedir.Open(filepath.Join(t.TempDir(), "state"))
	if err != nil {
		t.Fatal(err)
	}
	defer dir.Close()
	choices := ports.Selected(dir)
	for _, port := range []uint16{22, 5900} {
		if err := choices.Turn(port, true); err != nil {
			t.Fatal(err)
		}
	}
	deviceClosed := make(chan struct{}, 2)
	ssh := listen(t, func(conn net.Conn) {
		_, _ = io.Copy(conn, conn)
		_ = conn.Close()
		deviceClosed <- struct{}{}
	})
	vnc, _ := echo(t)
	b := newBench(t, nil)
	// Use disposable listeners for the two actual owner choices.
	b.permit = func(port uint16) context.Context {
		switch int(port) {
		case ssh.Port:
			return choices.Permit(22)
		case vnc:
			return choices.Permit(5900)
		default:
			return nil
		}
	}
	before := openStream(t, b, ssh.Port)
	other := openStream(t, b, vnc)
	exchange(t, before, "ssh before disable")
	exchange(t, other, "vnc before disable")

	for _, on := range []bool{false, true} {
		if err := choices.Turn(22, on); err != nil {
			t.Fatal(err)
		}
	}
	_ = before.SetReadDeadline(time.Now().Add(2 * time.Second))
	var timeout net.Error
	if _, err := before.Read(make([]byte, 1)); err == nil || (errors.As(err, &timeout) && timeout.Timeout()) {
		t.Fatalf("previous SSH stream stayed open: %v", err)
	}
	select {
	case <-deviceClosed:
	case <-time.After(2 * time.Second):
		t.Fatal("the local SSH listener still holds the revoked connection")
	}
	exchange(t, other, "vnc after disable")
	exchange(t, openStream(t, b, ssh.Port), "new ssh after re-enable")
}

func openStream(t *testing.T, b *bench, port int) net.Conn {
	t.Helper()
	stream, release, err := b.open(port, 5*time.Second)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(release)
	t.Cleanup(func() { stream.Close() })
	return stream
}

func TestBundledRDPClosesBothSidesWhenItsPermitEnds(t *testing.T) {
	grant, revoke := context.WithCancel(context.Background())
	t.Cleanup(revoke)
	b := newBench(t, nil)
	b.permit = func(port uint16) context.Context {
		if port == 3389 {
			return grant
		}
		return nil
	}
	hostClosed := make(chan struct{})
	b.rdp = func(context.Context) (net.Conn, error) {
		device, host := net.Pipe()
		go func() {
			defer close(hostClosed)
			defer host.Close()
			_, _ = io.Copy(host, host)
		}()
		return device, nil
	}

	stream := openStream(t, b, 3389)
	exchange(t, stream, "through the bundled host")
	revoke()
	_ = stream.SetReadDeadline(time.Now().Add(2 * time.Second))
	var timeout net.Error
	if _, err := stream.Read(make([]byte, 1)); err == nil || (errors.As(err, &timeout) && timeout.Timeout()) {
		t.Fatalf("the hub retained the revoked RDP stream: %v", err)
	}
	select {
	case <-hostClosed:
	case <-time.After(2 * time.Second):
		t.Fatal("the bundled host retained the revoked RDP stream")
	}
}

func TestAPermitWithdrawnWhileTheDeviceReachesTheHubRefusesTheOpenedStream(t *testing.T) {
	grant, withdraw := context.WithCancel(context.Background())
	t.Cleanup(withdraw)
	deviceClosed := make(chan struct{}, 1)
	local := listen(t, func(conn net.Conn) {
		_, _ = io.Copy(io.Discard, conn)
		_ = conn.Close()
		deviceClosed <- struct{}{}
	})
	b := newBench(t, nil)
	b.permit = func(port uint16) context.Context {
		if int(port) == local.Port {
			return grant
		}
		return nil
	}
	b.beforeHub = withdraw

	if _, _, err := b.open(local.Port, 5*time.Second); !errors.Is(err, dial.ErrRefused) {
		t.Fatalf("Open: %v, want ErrRefused", err)
	}
	select {
	case <-deviceClosed:
	case <-time.After(5 * time.Second):
		t.Fatal("the local listener still holds the connection of the withdrawn permit")
	}
}

// Task H172 (disposable, review only): what the existing Link request path does with the port of an
// application before the mode of an application exists. The record is
// docs/research/hosting/h172-link-channel.md.

const anApplication = "0190a000-0000-7000-8009-000000000001"

func TestH172AnOlderLinkRefusesARequestThatNamesOnlyAnApplication(t *testing.T) {
	var reached atomic.Bool
	socket := dialSocket(t, func(context.Context, netip.Addr, uint16) (net.Conn, func(), error) {
		reached.Store(true)
		return nil, nil, dial.ErrClosed
	})
	for _, line := range []string{
		"application " + theDevice.String() + " " + anApplication + "\n",
		"dial " + theDevice.String() + " " + anApplication + "\n",
	} {
		if word, _, _ := request(t, socket, line); word != "bad_request\n" {
			t.Errorf("for the line %q the dial socket said %q, want bad_request", line, word)
		}
	}
	if reached.Load() {
		t.Fatal("a request that names only an application reached a device")
	}
	id := strings.Repeat("0a", 16)
	if _, valid := dial.ParseRequest("application " + anApplication + " " + id); valid {
		t.Fatal("the device read a line that names only an application as a request")
	}
}

func TestH172TheDeviceRefusesThePortOfAnApplicationThatNoOwnerCanOpen(t *testing.T) {
	dir, err := statedir.Open(filepath.Join(t.TempDir(), "state"))
	if err != nil {
		t.Fatal(err)
	}
	defer dir.Close()
	choices := ports.Selected(dir)
	port, connections := echo(t)
	if err := choices.Turn(uint16(port), true); !errors.Is(err, ports.ErrNotAllowed) {
		t.Fatalf("the owner opened the port of an application: %v", err)
	}
	b := newBench(t, nil)
	b.permit = choices.Permit

	if _, _, err := b.open(port, 5*time.Second); !errors.Is(err, dial.ErrRefused) {
		t.Fatalf("Open: %v, want ErrRefused", err)
	}
	if connections.Load() != 0 {
		t.Fatal("the device connected to the port of an application")
	}
}

func TestDRS008ADeviceWithNoGatewayRefusesADirectSession(t *testing.T) {
	b := newBench(t, nil)
	viewer := tunnel.NewPrivateKey().Public()
	ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
	defer cancel()
	if _, _, err := b.desk.OpenSession(ctx, theDevice, viewer, b.ask); !errors.Is(err, dial.ErrRefused) {
		t.Fatalf("OpenSession gave %v, want ErrRefused", err)
	}
	key, _ := viewer.MarshalText()
	if line := <-b.asked; !strings.HasPrefix(line, "session ") || !strings.HasSuffix(line, " "+string(key)+"\n") || len(strings.Fields(line)) != 3 {
		t.Fatalf("the line on the reverse port is %q", line)
	}
}
