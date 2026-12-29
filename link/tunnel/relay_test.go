package tunnel_test

import (
	"context"
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"net/http/httptest"
	"slices"
	"sync/atomic"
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

// relayMap serves a relay map with one region of one node, and counts the reads.
func relayMap(t *testing.T, host, name string) (url string, reads *atomic.Int32) {
	t.Helper()
	reads = &atomic.Int32{}
	body := `{"Regions":{"7":{"RegionID":7,"RegionCode":"ams","RegionName":"` + name + `","Nodes":[{"Name":"7a","RegionID":7,"HostName":"` + host + `"}]}}}`
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {
		reads.Add(1)
		_, _ = io.WriteString(w, body)
	}))
	t.Cleanup(server.Close)
	return server.URL, reads
}

func sharedRelay(t *testing.T, host string) tunnel.Relay {
	t.Helper()
	var relay tunnel.Relay
	region := `{"RegionID":1,"RegionCode":"1","Nodes":[{"Name":"` + host + `","RegionID":1,"HostName":"` + host + `"}]}`
	if err := json.Unmarshal([]byte(region), &relay); err != nil {
		t.Fatal(err)
	}
	return relay
}

func TestTRL002ASharedRelayTakesTheNameOfItsRegionFromTheRelayMap(t *testing.T) {
	url, _ := relayMap(t, "derp7.example.org", "Amsterdam")
	relay := sharedRelay(t, "derp7.example.org")
	if relay.RegionName() != "1" {
		t.Fatalf("a relay with no name is named %q, want its code", relay.RegionName())
	}
	named := relay.NamedFrom(context.Background(), url)
	if named.RegionName() != "Amsterdam" || named.Name() != "1" || !named.SameAs(relay) {
		t.Fatalf("the named relay is %q (code %q), want Amsterdam and the same relay", named.RegionName(), named.Name())
	}
	if relay.RegionName() != "1" {
		t.Error("the lookup changed the relay that it was given")
	}
}

func TestTRL002ARelayThatTheMapDoesNotNameKeepsItsCode(t *testing.T) {
	url, reads := relayMap(t, "derp7.example.org", "Amsterdam")
	if got := sharedRelay(t, "derp9.example.org").NamedFrom(context.Background(), url).RegionName(); got != "1" {
		t.Errorf("a relay that is not in the map is named %q, want its code", got)
	}
	if got := sharedRelay(t, "derp7.example.org").NamedFrom(context.Background(), "http://127.0.0.1:1/none").RegionName(); got != "1" {
		t.Errorf("with a map that cannot be read the relay is named %q, want its code", got)
	}
	own, err := tunnel.OwnRelay("relay.example.org")
	if err != nil {
		t.Fatal(err)
	}
	before := reads.Load()
	if got := own.NamedFrom(context.Background(), url).RegionName(); got != "relay.example.org" || reads.Load() != before {
		t.Errorf("an own relay is named %q after %d reads of the map; want its host and no read", got, reads.Load()-before)
	}
	if got := sharedRelay(t, "192.0.2.7").NamedFrom(context.Background(), url).RegionName(); got != "1" || reads.Load() != before {
		t.Errorf("a relay named by an address is named %q after a read of the map", got)
	}
}
