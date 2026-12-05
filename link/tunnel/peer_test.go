package tunnel_test

import (
	"context"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
)

// The spike L1-12 (docs/research/compute/peer-path-spike.md): a device reaches a port of a different device, with
// the node as a server of its own beside its link to the hub, and the caller with its one device key on both links.
func peerPath(t *testing.T, want tunnel.PathKind) {
	hub := startHub(t, newIdentity(t), admitAll)
	serveEcho(t, hub)
	nodeKey, callerKey := tunnel.NewPrivateKey(), tunnel.NewPrivateKey()
	nodeLink := newDevice(t, hub, nodeKey)

	node := startHub(t, newIdentity(t), func(k tunnel.DeviceKey) bool { return k == callerKey.Public() })
	serveEcho(t, node)
	callerLink := newDevice(t, hub, callerKey)
	toNode := newDevice(t, node, callerKey)

	echo(t, dial(t, toNode), "a model request")
	echo(t, dial(t, nodeLink), "the node's own link")
	echo(t, dial(t, callerLink), "the caller's own link")
	waitForPath(t, toNode, want)

	stranger := newDevice(t, node, tunnel.NewPrivateKey())
	ctx, cancel := context.WithTimeout(context.Background(), 3*time.Second)
	defer cancel()
	if c, err := stranger.Dial(ctx, echoPort); err == nil {
		c.Close()
		t.Fatal("a caller that the node did not admit opened a stream")
	}
}

func TestL112ADeviceReachesTheServerOfADifferentDeviceOnADirectPath(t *testing.T) {
	peerPath(t, tunnel.PathDirect)
}

func TestL112ADeviceReachesTheServerOfADifferentDeviceThroughTheRelay(t *testing.T) {
	testbed.ForceRelay(t)
	peerPath(t, tunnel.PathRelayed)
}
