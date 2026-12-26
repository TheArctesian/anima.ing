// Package testbed gives tests a relay on loopback, so that no link test needs the internet.
package testbed

import (
	"context"
	"crypto/tls"
	"encoding/json"
	"net"
	"net/http"
	"net/http/httptest"
	"os"
	"sync"
	"testing"

	"github.com/TheArctesian/anima/link/tunnel"
	"tailscale.com/derp/derpserver"
	"tailscale.com/envknob"
	"tailscale.com/net/netcheck"
	"tailscale.com/syncs"
	"tailscale.com/tailcfg"
	"tailscale.com/tstest/integration"
	"tailscale.com/types/key"
	"tailscale.com/types/logger"
)

// Main is the TestMain of each package that starts a tunnel; it stops the library's outside network checks.
func Main(m *testing.M) {
	envknob.Setenv("IN_TS_TEST", "true")
	netcheck.HookStartCaptivePortalDetection.SetForTest(func(context.Context, *netcheck.Client, *tailcfg.DERPMap, tailcfg.DERPRegionID, func(bool)) (<-chan struct{}, func()) {
		return syncs.ClosedChan(), func() {}
	})
	os.Exit(m.Run())
}

// StartRelay starts a relay on loopback for one test.
func StartRelay(t testing.TB) tunnel.Relay {
	t.Helper()
	return StartRelayAt(t, "127.0.0.1")
}

// StartRelayAt starts a relay on an address of this computer for one test.
func StartRelayAt(t testing.TB, address string) tunnel.Relay {
	t.Helper()
	regions := integration.RunDERPAndSTUN(t, logger.Discard, address).Regions
	text, err := json.Marshal(regions[1])
	if err != nil {
		t.Fatal(err)
	}
	var relay tunnel.Relay
	if err := json.Unmarshal(text, &relay); err != nil {
		t.Fatal(err)
	}
	return relay
}

// StartRefusingRelay starts a relay on loopback that refuses each key, like a relay of another network.
func StartRefusingRelay(t testing.TB) tunnel.Relay {
	t.Helper()
	return StartVerifyingRelay(t, func(tunnel.DeviceKey) bool { return false })
}

// StartVerifyingRelay starts a relay on loopback that asks admit for each key that connects, as `derper`
// does with `-verify-client-url`.
func StartVerifyingRelay(t testing.TB, admit func(tunnel.DeviceKey) bool) tunnel.Relay {
	t.Helper()
	verifier := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		var request tailcfg.DERPAdmitClientRequest
		var asked tunnel.DeviceKey
		allow := false
		if json.NewDecoder(r.Body).Decode(&request) == nil {
			if text, err := request.NodePublic.MarshalText(); err == nil && asked.UnmarshalText(text) == nil {
				allow = admit(asked)
			}
		}
		_ = json.NewEncoder(w).Encode(tailcfg.DERPAdmitClientResponse{Allow: allow})
	}))
	t.Cleanup(verifier.Close)
	relay := derpserver.New(key.NewNode(), logger.Discard)
	relay.SetVerifyClientURL(verifier.URL)
	node, _ := startNode(t, "r1", relay)
	return relayOf(t, "verifying", node)
}

// StartTwoNodeRelay starts a relay of two nodes on loopback that are not meshed, and gives a function that
// stops its first node.
func StartTwoNodeRelay(t testing.TB) (relay tunnel.Relay, stopFirst func()) {
	t.Helper()
	first, stopFirst := startNode(t, "n1", derpserver.New(key.NewNode(), logger.Discard))
	second, _ := startNode(t, "n2", derpserver.New(key.NewNode(), logger.Discard))
	return relayOf(t, "two", first, second), stopFirst
}

func startNode(t testing.TB, name string, relay *derpserver.Server) (*tailcfg.DERPNode, func()) {
	server := httptest.NewUnstartedServer(derpserver.Handler(relay))
	server.Config.TLSNextProto = map[string]func(*http.Server, *tls.Conn, http.Handler){}
	server.StartTLS()
	stop := sync.OnceFunc(func() {
		server.CloseClientConnections()
		relay.Close()
		server.Close()
	})
	t.Cleanup(stop)
	return &tailcfg.DERPNode{
		Name: name, RegionID: 1, HostName: "127.0.0.1", IPv4: "127.0.0.1", IPv6: "none",
		STUNPort: -1, DERPPort: server.Listener.Addr().(*net.TCPAddr).Port, InsecureForTests: true,
	}, stop
}

func relayOf(t testing.TB, code string, nodes ...*tailcfg.DERPNode) tunnel.Relay {
	t.Helper()
	text, err := json.Marshal(&tailcfg.DERPRegion{RegionID: 1, RegionCode: code, Nodes: nodes})
	if err != nil {
		t.Fatal(err)
	}
	var relay tunnel.Relay
	if err := json.Unmarshal(text, &relay); err != nil {
		t.Fatal(err)
	}
	return relay
}

// ForceRelay sends all traffic through the relay; call it before a hub or device starts, outside parallel tests.
func ForceRelay(t testing.TB) {
	t.Helper()
	envknob.Setenv("TS_DEBUG_ALWAYS_USE_DERP", "true")
	t.Cleanup(func() { envknob.Setenv("TS_DEBUG_ALWAYS_USE_DERP", "") })
}
