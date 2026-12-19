package exit

import (
	"context"
	"io"
	"sync/atomic"

	"github.com/TheArctesian/anima/link/tunnel"
)

// Peers counts the other devices that use this computer as an exit now (UPD-013). The zero value counts none.
type Peers struct{ now atomic.Int64 }

// Now is the number of devices that use this computer as an exit at this moment.
func (p *Peers) Now() int { return int(p.now.Load()) }

// OfferOn runs OfferOn and counts its device for the whole run. A device counts from the start of its offer
// until its exit has closed, so a device that connects now counts too.
func (p *Peers) OfferOn(ctx context.Context, value string, relay tunnel.Relay, out io.Writer) error {
	p.now.Add(1)
	defer p.now.Add(-1)
	return OfferOn(ctx, value, relay, out)
}
