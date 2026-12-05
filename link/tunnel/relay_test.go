package tunnel_test

import (
	"context"
	"encoding/json"
	"errors"
	"slices"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
)

func TestLNK007ARelayThatRefusesTheHubIsAnErrorAtStart(t *testing.T) {
	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()
	began := time.Now()
	_, err := tunnel.StartHub(ctx, tunnel.HubConfig{
		Key: tunnel.NewPrivateKey(), PresharedKey: tunnel.NewPresharedKey(),
		Relay: testbed.StartRefusingRelay(t), Admit: admitAll,
	})
	if !errors.Is(err, tunnel.ErrRelay) {
		t.Fatalf("a hub on a relay that refuses it: err = %v after %v, want ErrRelay", err, time.Since(began).Round(time.Second))
	}
}

func TestLNK007TheRelayCheckLeavesNoDeviceBehind(t *testing.T) {
	hub := startHub(t, newIdentity(t), func(tunnel.DeviceKey) bool { return false })
	for device, path := range hub.Paths() {
		if path.Kind != tunnel.PathNone {
			t.Errorf("after the start a key is connected that no list holds: %s", device)
		}
	}
}

func TestLNK007AnOwnRelayIsAHostNameWithAnOptionalPort(t *testing.T) {
	for _, good := range []string{"relay.example.org", "relay.example.org:8443", "192.0.2.7:443", "relay-1"} {
		relay, err := tunnel.OwnRelay(good)
		if err != nil || relay.IsZero() || relay.Name() == "" {
			t.Errorf("OwnRelay(%q) = %v, want a relay with a name", good, err)
		}
	}
	for _, bad := range []string{"", ":443", "relay.example.org:0", "relay.example.org:port", "bad host", "host/path", "a\x1bb"} {
		if _, err := tunnel.OwnRelay(bad); !errors.Is(err, tunnel.ErrBadRelay) {
			t.Errorf("OwnRelay(%q) = %v, want ErrBadRelay", bad, err)
		}
	}
}

func TestTwoRelaysAreOneOnlyWithTheSameHostAndPort(t *testing.T) {
	relay := func(text string) tunnel.Relay {
		made, err := tunnel.OwnRelay(text)
		if err != nil {
			t.Fatal(err)
		}
		return made
	}
	if !relay("relay.example.org").SameAs(relay("relay.example.org:443")) {
		t.Error("a relay with no port is the relay on port 443")
	}
	if relay("relay.example.org").SameAs(relay("relay.example.org:8443")) || relay("a.example.org").SameAs(relay("b.example.org")) {
		t.Error("another port or another host is another relay")
	}
	if relay("relay.example.org").SameAs(tunnel.Relay{}) || !(tunnel.Relay{}).SameAs(tunnel.Relay{}) {
		t.Error("no relay is the same as no relay only")
	}
}

func TestHMD077ARelayOfMoreThanOneNodeIsAListWithEachNodeOnce(t *testing.T) {
	for _, good := range []string{"a.example.org,b.example.org", "a.example.org:8443,b.example.org", "a.example.org,a.example.org:8443"} {
		relay, err := tunnel.OwnRelay(good)
		if err != nil || relay.Name() != "a.example.org" {
			t.Errorf("OwnRelay(%q) = %q, %v; want a relay named for its first node", good, relay.Name(), err)
		}
	}
	for _, bad := range []string{"a.example.org,", ",b.example.org", "a.example.org,,b.example.org", "a.example.org, b.example.org", "a.example.org,a.example.org:443"} {
		if _, err := tunnel.OwnRelay(bad); !errors.Is(err, tunnel.ErrBadRelay) {
			t.Errorf("OwnRelay(%q) = %v, want ErrBadRelay", bad, err)
		}
	}
}

func TestHMD077TwoRelaysAreOneOnlyWithTheSameNodes(t *testing.T) {
	relay := func(text string) tunnel.Relay {
		made, err := tunnel.OwnRelay(text)
		if err != nil {
			t.Fatal(err)
		}
		return made
	}
	two := relay("a.example.org,b.example.org")
	if !two.SameAs(relay("a.example.org:443,b.example.org:443")) {
		t.Error("the same nodes are the same relay")
	}
	for _, other := range []string{"a.example.org,c.example.org", "a.example.org", "a.example.org,b.example.org:8443", "b.example.org,a.example.org"} {
		if two.SameAs(relay(other)) || relay(other).SameAs(two) {
			t.Errorf("the relay of %q is a different relay", other)
		}
	}
}

func TestHMD083ANodeThatCarriesNoTrafficIsNotANodeOfTheRelay(t *testing.T) {
	var relay tunnel.Relay
	region := `{"RegionID":1,"RegionCode":"ams","Nodes":[{"Name":"s","HostName":"stun.example","STUNOnly":true},{"Name":"a","HostName":"derp.example"}]}`
	if err := json.Unmarshal([]byte(region), &relay); err != nil {
		t.Fatal(err)
	}
	if nodes := relay.Nodes(); !slices.Equal(nodes, []string{"derp.example"}) || relay.Kind() != tunnel.SharedKind {
		t.Errorf("nodes %q of kind %q; want derp.example of a shared relay", nodes, relay.Kind())
	}
}
