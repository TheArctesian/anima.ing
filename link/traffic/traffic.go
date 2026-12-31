// Package traffic keeps the bytes of each device of the link across the restarts of the counters of the tunnel
// (LNK-019). The counters start again at zero when a device connects again, and a renewal gives the device a new
// key; the totals are kept by the link address, which stays.
package traffic

import (
	"net/netip"
	"sync"

	"github.com/TheArctesian/anima/link/tunnel"
)

type counters struct{ sent, received int64 }

// Totals keeps the bytes of each device since the hub link started. The zero value is empty.
type Totals struct {
	mu   sync.Mutex
	last map[tunnel.DeviceKey]counters
	sum  map[netip.Addr]counters
}

// Read takes a reading of the counters of the tunnel and adds what each device sent and received since the reading
// before. addressOf gives the link address of a key; a key with no address is not counted.
func (t *Totals) Read(peers map[tunnel.DeviceKey]tunnel.Peer, addressOf func(tunnel.DeviceKey) (netip.Addr, bool)) {
	t.mu.Lock()
	defer t.mu.Unlock()
	if t.last == nil {
		t.last, t.sum = map[tunnel.DeviceKey]counters{}, map[netip.Addr]counters{}
	}
	for key, peer := range peers {
		address, known := addressOf(key)
		if !known {
			continue
		}
		now, before := counters{peer.Sent, peer.Received}, t.last[key]
		total := t.sum[address]
		total.sent += added(before.sent, now.sent)
		total.received += added(before.received, now.received)
		t.sum[address], t.last[key] = total, now
	}
}

// added is the growth of a counter. A counter lower than before started again at zero, so all of it is new.
func added(before, now int64) int64 {
	if now < before {
		return max(now, 0)
	}
	return now - before
}

// Of gives the bytes to and from a device since the hub link started.
func (t *Totals) Of(device netip.Addr) (sent, received int64) {
	t.mu.Lock()
	defer t.mu.Unlock()
	total := t.sum[device]
	return total.sent, total.received
}
