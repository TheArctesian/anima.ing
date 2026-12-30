package dial_test

// Task H172 (disposable, review only): what the existing Link request path does with the port of an
// application before the mode of an application exists. The record is
// docs/research/hosting/h172-link-channel.md.

import (
	"errors"
	"path/filepath"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/dial"
	"github.com/TheArctesian/anima/link/ports"
	"github.com/TheArctesian/anima/link/statedir"
)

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
