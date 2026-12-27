package directsession_test

import (
	"bufio"
	"context"
	"encoding/json"
	"io"
	"net"
	"os"
	"strings"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/directsession"
	"github.com/TheArctesian/anima/link/directsession/testgateway"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
)

func TestMain(m *testing.M) {
	if testgateway.Asked() {
		testgateway.Run()
		return
	}
	testbed.Main(m)
}

const (
	displayPort = 5900
	limit       = 20 * time.Second
	// atOnce is the limit of K4 Section 15.5 for the end of a session, with some more for a busy machine.
	atOnce = 3 * time.Second
)

func within[T any](t *testing.T, limit time.Duration, what string, from <-chan T) T {
	t.Helper()
	select {
	case got := <-from:
		return got
	case <-time.After(limit):
		t.Fatalf("no %s in %s", what, limit)
		panic("unreachable")
	}
}

// ends gives two connected loopback connections.
func ends(t *testing.T) (one, other net.Conn) {
	t.Helper()
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	defer listener.Close()
	if one, err = net.Dial("tcp", listener.Addr().String()); err != nil {
		t.Fatal(err)
	}
	if other, err = listener.Accept(); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		one.Close()
		other.Close()
	})
	return one, other
}

// shown is a device that shows itself in one session, seen from the hub: its control stream and its display.
type shown struct {
	control  net.Conn
	lines    *bufio.Reader
	address  tunnel.Address
	displays chan net.Conn
	ended    chan error
	stop     context.CancelFunc
}

func show(t *testing.T, viewer tunnel.DeviceKey) *shown {
	t.Helper()
	program, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	return showWith(t, viewer, &directsession.Shown{Gateway: program})
}

func showWith(t *testing.T, viewer tunnel.DeviceKey, device *directsession.Shown) *shown {
	t.Helper()
	hub, control := ends(t)
	s := &shown{control: hub, lines: bufio.NewReader(hub), displays: make(chan net.Conn, 1), ended: make(chan error, 1)}
	asked := directsession.Asked{Viewer: viewer, Relay: testbed.StartRelay(t), Display: func(_ context.Context, port uint16) (net.Conn, func(), error) {
		if port != displayPort {
			return nil, nil, net.ErrClosed
		}
		display, server := ends(t)
		s.displays <- server
		return display, func() {}, nil
	}}
	ctx, stop := context.WithCancel(context.Background())
	s.stop = stop
	done := make(chan struct{})
	go func() {
		defer close(done)
		s.ended <- device.Serve(ctx, asked, control)
	}()
	t.Cleanup(func() {
		stop()
		within(t, limit, "end of the session", done)
	})
	s.hears(t)
	return s
}

// hears is the hub's end of a control stream that a device opened.
func hears(t *testing.T, control net.Conn) *shown {
	t.Helper()
	s := &shown{control: control, lines: bufio.NewReader(control)}
	s.hears(t)
	return s
}

func (s *shown) hears(t *testing.T) {
	t.Helper()
	_ = s.control.SetReadDeadline(time.Now().Add(limit))
	address, err := testgateway.Offered(s.lines)
	if err != nil {
		t.Fatalf("the device gave no address: %v", err)
	}
	s.address = address
}

func (s *shown) line(t *testing.T) string {
	t.Helper()
	_ = s.control.SetReadDeadline(time.Now().Add(limit))
	line, err := s.lines.ReadString('\n')
	if err != nil {
		t.Fatalf("the control stream gave no line: %v", err)
	}
	return strings.TrimSuffix(line, "\n")
}

func (s *shown) says(t *testing.T, want string) {
	t.Helper()
	if got := s.line(t); got != want {
		t.Fatalf("the device said %q, want %q", got, want)
	}
}

func (s *shown) open(t *testing.T, open testgateway.Open) {
	t.Helper()
	line, err := json.Marshal(open)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := s.control.Write(append(line, '\n')); err != nil {
		t.Fatal(err)
	}
}

// view connects a viewer and gives the connection of its client.
func view(t *testing.T, key tunnel.PrivateKey, address tunnel.Address) (client net.Conn, ended <-chan error) {
	t.Helper()
	read, write := io.Pipe()
	done := make(chan error, 1)
	go func() {
		err := directsession.Viewer{Key: key, Relay: address.Relay()}.Connect(t.Context(), address, write)
		write.CloseWithError(io.EOF)
		done <- err
	}()
	local, err := bufio.NewReader(read).ReadString('\n')
	if err != nil {
		t.Fatalf("the viewer gave no local address: %v", <-done)
	}
	if client, err = net.Dial("tcp", strings.TrimSpace(local)); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { client.Close() })
	return client, done
}

func carries(t *testing.T, from, to net.Conn, text string) {
	t.Helper()
	if _, err := io.WriteString(from, text); err != nil {
		t.Fatal(err)
	}
	got := make([]byte, len(text))
	_ = to.SetReadDeadline(time.Now().Add(limit))
	if _, err := io.ReadFull(to, got); err != nil || string(got) != text {
		t.Fatalf("got %q (%v), want %q", got, err, text)
	}
}

// session is a session in which the client and the display are connected.
func session(t *testing.T) (device *shown, client, display net.Conn) {
	t.Helper()
	key := tunnel.NewPrivateKey()
	device = show(t, key.Public())
	client, _ = view(t, key, device.address)
	device.says(t, testgateway.Redeem)
	device.open(t, testgateway.Open{Port: displayPort})
	device.says(t, testgateway.Opened)
	return device, client, within(t, limit, "connection to the display", device.displays)
}
