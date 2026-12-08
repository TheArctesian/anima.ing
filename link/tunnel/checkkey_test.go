package tunnel_test

import (
	"context"
	"maps"
	"sync"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
)

// A relay controller holds the keys of a hub before the hub connects, so a second start must need no new key.
func TestHMD095ASecondStartNeedsNoKeyThatTheRelayDoesNotKnow(t *testing.T) {
	hubKey, psk := tunnel.NewPrivateKey(), tunnel.NewPresharedKey()
	var mu sync.Mutex
	learning := true
	known := map[tunnel.DeviceKey]bool{}
	relay := testbed.StartVerifyingRelay(t, func(k tunnel.DeviceKey) bool {
		mu.Lock()
		defer mu.Unlock()
		if learning {
			known[k] = true
		}
		return known[k]
	})
	start := func() {
		ctx, cancel := context.WithTimeout(t.Context(), 30*time.Second)
		defer cancel()
		hub, err := tunnel.StartHub(ctx, tunnel.HubConfig{
			Key: hubKey, PresharedKey: psk, Relay: relay, Admit: func(tunnel.DeviceKey) bool { return false },
		})
		if err != nil {
			t.Fatalf("the start: %v", err)
		}
		if err := hub.Close(); err != nil {
			t.Fatal(err)
		}
	}
	start()
	mu.Lock()
	learning = false
	first := maps.Clone(known)
	mu.Unlock()
	if len(first) != 2 || !first[hubKey.Public()] {
		t.Fatalf("a start used the keys %v, want the hub key and one check key", first)
	}
	start()
	if !first[hubKey.CheckKey().Public()] {
		t.Error("the start check does not use the check key that the hub can report")
	}
	if tunnel.NewPrivateKey().CheckKey().Public() == hubKey.CheckKey().Public() {
		t.Error("two hubs have one check key")
	}
}
