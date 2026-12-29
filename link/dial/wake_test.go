package dial_test

import (
	"context"
	"errors"
	"io"
	"net"
	"net/netip"
	"os"
	"path/filepath"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/dial"
	"github.com/TheArctesian/anima/link/testpath"
	"github.com/TheArctesian/anima/link/wake"
)

var target = wake.MAC{0x00, 0x1a, 0x2b, 0x3c, 0x4d, 0x5e}

func (b *bench) wakeOnLAN(limit time.Duration) error {
	ctx, cancel := context.WithTimeout(context.Background(), limit)
	defer cancel()
	return b.desk.Wake(ctx, theDevice, target, b.ask)
}

func TestTRL004TheDeviceSendsThePacketAndAnswersOK(t *testing.T) {
	b := newBench(t, nil)
	woken := make(chan wake.MAC, 1)
	b.wake = func(mac wake.MAC) error { woken <- mac; return nil }

	if err := b.wakeOnLAN(5 * time.Second); err != nil {
		t.Fatalf("the wake: %v, want ok", err)
	}
	if mac := <-woken; mac != target {
		t.Fatalf("the device woke %v, want %v", mac, target)
	}
	line := <-b.asked
	if !strings.HasPrefix(line, "wake ") || !strings.HasSuffix(line, " 00:1a:2b:3c:4d:5e\n") || len(strings.Fields(line)) != 3 {
		t.Fatalf("the line on the reverse port is %q", line)
	}
}

func TestTRL004TheDeviceRefusesWhenNoPacketWentOutOrWakeIsOff(t *testing.T) {
	for name, send := range map[string]func(wake.MAC) error{
		"no packet": func(wake.MAC) error { return wake.ErrNotSent },
		"off":       nil,
	} {
		b := newBench(t, nil)
		b.wake = send
		if err := b.wakeOnLAN(5 * time.Second); !errors.Is(err, dial.ErrRefused) {
			t.Errorf("%s: the wake gave %v, want ErrRefused", name, err)
		}
	}
}

func TestTRL004AnOlderDeviceIgnoresTheRequestAndTheHubWaitsForItsLimit(t *testing.T) {
	var desk dial.Desk
	ignored := func(line string) error {
		if _, valid := dial.ParseRequest(strings.TrimSuffix(line, "\n")); !valid {
			return errors.New("the line is not a request")
		}
		return nil
	}
	ctx, cancel := context.WithTimeout(context.Background(), 200*time.Millisecond)
	defer cancel()
	if err := desk.Wake(ctx, theDevice, target, ignored); !errors.Is(err, dial.ErrTimeout) {
		t.Fatalf("no answer gave %v, want ErrTimeout", err)
	}
	gone := func(string) error { return errors.New("no stream") }
	if err := desk.Wake(context.Background(), theDevice, target, gone); !errors.Is(err, dial.ErrNotConnected) {
		t.Fatalf("a device with no stream gave %v, want ErrNotConnected", err)
	}
}

func TestTRL004AWakeLineNeedsAnIDAndALowerCaseMAC(t *testing.T) {
	id := strings.Repeat("ab", 16)
	request, valid := dial.ParseRequest("wake " + id + " 00:1a:2b:3c:4d:5e")
	if !valid || request.Wake == nil || *request.Wake != target || request.Port != 0 {
		t.Fatalf("ParseRequest = %+v, %v", request, valid)
	}
	for _, line := range []string{
		"wake " + id, "wake " + id + " 00:1A:2B:3C:4D:5E", "wake " + id + " 00:1a:2b:3c:4d", "wake short 00:1a:2b:3c:4d:5e",
		"wake " + id + " 00:1a:2b:3c:4d:5e more",
	} {
		if _, valid := dial.ParseRequest(line); valid {
			t.Errorf("ParseRequest(%q) is valid", line)
		}
	}
}

func wakeSocket(t *testing.T, asker dial.WakeAsker) string {
	t.Helper()
	folder, err := testpath.MkdirTemp("wake")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { os.RemoveAll(folder) })
	path := filepath.Join(folder, "dial.sock")
	listener, err := net.Listen("unix", path)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { listener.Close() })
	go dial.ServeWithUpdates(listener, dial.Destinations{Wake: asker})
	return path
}

func TestTRL004TheDialSocketAnswersAWakeWithOneWordAndCloses(t *testing.T) {
	for _, c := range []struct {
		err  error
		want string
	}{
		{nil, "ok\n"}, {dial.ErrRefused, "refused\n"}, {dial.ErrNotConnected, "not_connected\n"},
		{dial.ErrTimeout, "timeout\n"}, {dial.ErrBadRequest, "bad_request\n"},
	} {
		type wakeAsked struct {
			device netip.Addr
			mac    wake.MAC
		}
		asks := make(chan wakeAsked, 1)
		socket := wakeSocket(t, func(_ context.Context, device netip.Addr, mac wake.MAC) error {
			asks <- wakeAsked{device, mac}
			return c.err
		})
		word, reader, _ := request(t, socket, "wake "+theDevice.String()+" 00:1a:2b:3c:4d:5e\n")
		if word != c.want {
			t.Errorf("for %v the socket said %q, want %q", c.err, word, c.want)
		}
		if rest, err := io.ReadAll(reader); len(rest) != 0 || err != nil {
			t.Errorf("for %v the socket sent %q after its word (%v)", c.err, rest, err)
		}
		if got := <-asks; got.device != theDevice || got.mac != target {
			t.Errorf("the hub link was asked to wake %v through %v", got.mac, got.device)
		}
	}
}

func TestTRL004TheDialSocketRefusesAWakeLineThatIsNotValid(t *testing.T) {
	var called atomic.Bool
	socket := wakeSocket(t, func(context.Context, netip.Addr, wake.MAC) error { called.Store(true); return nil })
	for _, line := range []string{
		"wake\n", "wake " + theDevice.String() + "\n", "wake not-an-address 00:1a:2b:3c:4d:5e\n",
		"wake " + theDevice.String() + " 00:1A:2B:3C:4D:5E\n", "wake " + theDevice.String() + " 00:1a:2b:3c:4d:5e 9\n",
	} {
		if word, _, _ := request(t, socket, line); word != "bad_request\n" {
			t.Errorf("for the line %q the socket said %q", line, word)
		}
	}
	if called.Load() {
		t.Fatal("a line that is not a wake reached the hub link")
	}
	off := wakeSocket(t, nil)
	if word, _, _ := request(t, off, "wake "+theDevice.String()+" 00:1a:2b:3c:4d:5e\n"); word != "bad_request\n" {
		t.Fatalf("a socket with no wake said %q", word)
	}
}

// awakeCount counts the streams that keep the computer awake and those that ended.
type awakeCount struct {
	kept, ended atomic.Int32
	port        atomic.Int32
}

func (a *awakeCount) keep(port uint16) func() {
	a.kept.Add(1)
	a.port.Store(int32(port))
	return func() { a.ended.Add(1) }
}

func waitFor(t *testing.T, what string, done func() bool) {
	t.Helper()
	deadline := time.Now().Add(5 * time.Second)
	for !done() {
		if time.Now().After(deadline) {
			t.Fatalf("%s did not happen in 5 s", what)
		}
		time.Sleep(10 * time.Millisecond)
	}
}

func TestTRL003AStreamThatCarriesBytesKeepsTheComputerAwakeUntilItCloses(t *testing.T) {
	port, _ := echo(t)
	b := newBench(t, func(asked uint16) bool { return int(asked) == port })
	var awake awakeCount
	b.awake = awake.keep

	stream, release, err := b.open(port, 10*time.Second)
	if err != nil {
		t.Fatalf("Open: %v", err)
	}
	exchange(t, stream, "the first message of a display client")
	if awake.kept.Load() != 1 || int(awake.port.Load()) != port || awake.ended.Load() != 0 {
		t.Fatalf("an open stream: kept %d for port %d, ended %d", awake.kept.Load(), awake.port.Load(), awake.ended.Load())
	}
	stream.Close()
	release()
	waitFor(t, "the end of the hold", func() bool { return awake.ended.Load() == 1 })
}

func TestTRL003AStreamThatCarriesNoByteKeepsNothingAwake(t *testing.T) {
	port, connections := echo(t)
	b := newBench(t, func(asked uint16) bool { return int(asked) == port })
	var awake awakeCount
	b.awake = awake.keep

	// A TCP check opens the port and closes it.
	stream, release, err := b.open(port, 10*time.Second)
	if err != nil {
		t.Fatalf("Open: %v", err)
	}
	waitFor(t, "the local connection", func() bool { return connections.Load() == 1 })
	stream.Close()
	release()
	waitFor(t, "the end of the stream", func() bool { return b.delivered.Load() == 1 })
	if awake.kept.Load() != 0 {
		t.Fatal("a stream with no byte kept the computer awake")
	}
}
