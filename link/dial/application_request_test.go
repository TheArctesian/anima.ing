package dial_test

// Task H172 (disposable, review only): what the existing Link request path does with the port of an
// application before the mode of an application exists. The record is
// docs/research/hosting/h172-link-channel.md.

import (
	"context"
	"errors"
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
)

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
