package traffic_test

import (
	"net/netip"
	"testing"

	"github.com/TheArctesian/anima/link/traffic"
	"github.com/TheArctesian/anima/link/tunnel"
)

var (
	laptop = netip.MustParseAddr("fd41:4e49:4d41::7")
	oldKey = tunnel.NewPrivateKey().Public()
	newKey = tunnel.NewPrivateKey().Public()
	other  = tunnel.NewPrivateKey().Public()
)

func addressOf(key tunnel.DeviceKey) (netip.Addr, bool) {
	return laptop, key == oldKey || key == newKey
}

func reading(key tunnel.DeviceKey, sent, received int64) map[tunnel.DeviceKey]tunnel.Peer {
	return map[tunnel.DeviceKey]tunnel.Peer{key: {Sent: sent, Received: received}}
}

func expect(t *testing.T, totals *traffic.Totals, sent, received int64) {
	t.Helper()
	if gotSent, gotReceived := totals.Of(laptop); gotSent != sent || gotReceived != received {
		t.Fatalf("the totals are %d sent and %d received, want %d and %d", gotSent, gotReceived, sent, received)
	}
}

func TestLNK019TheTotalsKeepTheBytesAcrossARestartOfTheCounters(t *testing.T) {
	var totals traffic.Totals
	expect(t, &totals, 0, 0)
	totals.Read(reading(oldKey, 100, 1000), addressOf)
	totals.Read(reading(oldKey, 150, 1200), addressOf)
	expect(t, &totals, 150, 1200)
	// The device connected again: the counters started at zero.
	totals.Read(reading(oldKey, 40, 30), addressOf)
	expect(t, &totals, 190, 1230)
	totals.Read(reading(oldKey, 40, 30), addressOf)
	expect(t, &totals, 190, 1230)
}

func TestLNK019TheTotalsStayWithTheLinkAddressAcrossARenewal(t *testing.T) {
	var totals traffic.Totals
	totals.Read(reading(oldKey, 500, 600), addressOf)
	both := map[tunnel.DeviceKey]tunnel.Peer{oldKey: {Sent: 700, Received: 650}, newKey: {Sent: 10, Received: 20}}
	totals.Read(both, addressOf)
	expect(t, &totals, 710, 670)
	totals.Read(reading(newKey, 15, 25), addressOf)
	expect(t, &totals, 715, 675)
}

func TestLNK019AKeyWithNoAddressIsNotCounted(t *testing.T) {
	var totals traffic.Totals
	totals.Read(reading(other, 999, 999), addressOf)
	expect(t, &totals, 0, 0)
}
