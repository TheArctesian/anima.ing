package exit_test

import (
	"bufio"
	"context"
	"io"
	"strings"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/exit"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
)

// offerTo starts an exit for one new caller and returns when the exit waits for that device; stop ends it and
// returns when the offer has returned.
func offerTo(t *testing.T, peers *exit.Peers, relay tunnel.Relay) (stop func()) {
	t.Helper()
	caller, err := tunnel.NewPrivateKey().Public().MarshalText()
	if err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithCancel(t.Context())
	read, write := io.Pipe()
	done := make(chan struct{})
	go func() {
		defer close(done)
		_ = peers.OfferOn(ctx, string(caller), relay, write)
		write.Close()
	}()
	stop = func() {
		cancel()
		select {
		case <-done:
		case <-time.After(30 * time.Second):
			t.Fatal("the offer did not end after its context")
		}
	}
	t.Cleanup(stop)
	line, err := bufio.NewReader(read).ReadString('\n')
	if err != nil || !strings.HasPrefix(line, "anima-exit.1.") {
		t.Fatalf("the offer printed no exit code: %v", err)
	}
	go func() { _, _ = io.Copy(io.Discard, read) }()
	return stop
}

func TestUPD013PeersCountEachExitFromItsOfferUntilItHasClosed(t *testing.T) {
	relay := testbed.StartRelay(t)
	var peers exit.Peers
	if got := peers.Now(); got != 0 {
		t.Fatalf("before any offer: %d peers, want 0", got)
	}
	stopFirst := offerTo(t, &peers, relay)
	stopSecond := offerTo(t, &peers, relay)
	if got := peers.Now(); got != 2 {
		t.Fatalf("two exits wait for their devices: %d peers, want 2", got)
	}
	stopFirst()
	if got := peers.Now(); got != 1 {
		t.Fatalf("one exit has closed: %d peers, want 1", got)
	}
	stopSecond()
	if got := peers.Now(); got != 0 {
		t.Fatalf("each exit has closed: %d peers, want 0", got)
	}
}

func TestUPD013AnOfferThatFailsLeavesNoPeer(t *testing.T) {
	var peers exit.Peers
	if err := peers.OfferOn(t.Context(), "not a device key", tunnel.Relay{}, io.Discard); err == nil {
		t.Fatal("an offer to a caller that is not a key succeeded")
	}
	if got := peers.Now(); got != 0 {
		t.Fatalf("after a failed offer: %d peers, want 0", got)
	}
}
