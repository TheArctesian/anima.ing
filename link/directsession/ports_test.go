package directsession_test

import (
	"context"
	"errors"
	"fmt"
	"io"
	"net"
	"net/netip"
	"os"
	"strings"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/dial"
	"github.com/TheArctesian/anima/link/directsession"
	"github.com/TheArctesian/anima/link/directsession/testgateway"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
)

// The owner's list of open ports holds for a direct session as it does for one through the hub: the display is
// kept awake while it is shown, and it closes when the owner closes the port.
func TestHMD049ADirectSessionHasTheRulesOfTheOpenPorts(t *testing.T) {
	display, port := screen(t)
	permit, withdraw := context.WithCancel(context.Background())
	defer withdraw()
	program, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	relay := testbed.StartRelay(t)
	awake, asleep := make(chan uint16, 1), make(chan struct{})
	device := netip.MustParseAddr("fd41:4e49:4d41::7")
	var desk dial.Desk
	local := dial.Local{
		Permit: func(asked uint16) context.Context {
			if asked == port {
				return permit
			}
			return nil
		},
		Awake:    func(asked uint16) func() { awake <- asked; return func() { close(asleep) } },
		Relay:    func() tunnel.Relay { return relay },
		Sessions: &directsession.Shown{Gateway: program},
		Hub: func(context.Context) (net.Conn, error) {
			stream, reverse := ends(t)
			go func() { desk.Deliver(device, reverse); reverse.Close() }()
			return stream, nil
		},
	}
	key := tunnel.NewPrivateKey()
	ctx, cancel := context.WithTimeout(t.Context(), limit)
	defer cancel()
	control, release, err := desk.OpenSession(ctx, device, key.Public(), func(line string) error {
		request, _ := dial.ParseRequest(strings.TrimSuffix(line, "\n"))
		go local.Give(context.Background(), request)
		return nil
	})
	if err != nil {
		t.Fatalf("OpenSession: %v", err)
	}
	defer release()
	hub := hears(t, control)
	client, _ := view(t, key, hub.address)
	fmt.Fprintf(control, "{\"port\":%d}\n", port)
	shown := within(t, limit, "connection to the display", display)
	carries(t, client, shown, "input")
	if kept := within(t, limit, "display that is kept awake", awake); kept != port {
		t.Errorf("the display of port %d is kept awake, want port %d", kept, port)
	}

	withdraw()
	closes(t, shown, "the connection to the display")
	within(t, atOnce, "end of the hold", asleep)
	_ = control.SetReadDeadline(time.Now().Add(atOnce))
	if said, err := io.ReadAll(hub.lines); errors.Is(err, os.ErrDeadlineExceeded) || !strings.HasSuffix(string(said), testgateway.Ended+"\n") {
		t.Fatalf("the device said %q (%v), want the end of the session last", said, err)
	}
}

// screen is a display of this computer: a listener on a port, and the connections to it.
func screen(t *testing.T) (<-chan net.Conn, uint16) {
	t.Helper()
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { listener.Close() })
	connections := make(chan net.Conn, 1)
	go func() {
		if conn, err := listener.Accept(); err == nil {
			connections <- conn
		}
	}()
	return connections, listener.Addr().(*net.TCPAddr).AddrPort().Port()
}
