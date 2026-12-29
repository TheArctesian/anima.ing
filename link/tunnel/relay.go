package tunnel

import (
	"cmp"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"net"
	"slices"
	"strconv"
	"strings"

	"github.com/tailscale/tailcat"
	"tailscale.com/tailcfg"
)

// ErrBadRelay means that a text does not name a relay.
var ErrBadRelay = errors.New("tunnel: a relay is a host name, or a host name and a port; more than one node is a list of these with commas, each node once")

// ownRegion is the region number of a relay that is not in Tailscale's map.
const ownRegion = 900

// OwnRelay describes an operator-run relay (LNK-007) from "host" or "host:port"; the port defaults to 443.
// A comma list gives one relay of more than one node (HMD-077). A device takes the nodes in this order.
func OwnRelay(list string) (Relay, error) {
	var nodes []*tailcfg.DERPNode
	for text := range strings.SplitSeq(list, ",") {
		node, err := ownNode(text)
		if err != nil || slices.ContainsFunc(nodes, func(held *tailcfg.DERPNode) bool { return sameNode(held, node) }) {
			return Relay{}, ErrBadRelay
		}
		if len(nodes) > 0 {
			// The first node keeps the name "own", so that a relay of one node is saved as before (LNK-001).
			node.Name = fmt.Sprintf("own%d", len(nodes)+1)
		}
		nodes = append(nodes, node)
	}
	name := nodes[0].HostName
	return Relay{&tailcfg.DERPRegion{RegionID: ownRegion, RegionCode: name, RegionName: name, Nodes: nodes}}, nil
}

func ownNode(hostPort string) (*tailcfg.DERPNode, error) {
	host, port := hostPort, 443
	if h, p, err := net.SplitHostPort(hostPort); err == nil {
		number, err := strconv.Atoi(p)
		if err != nil || number < 1 || number > 65535 {
			return nil, ErrBadRelay
		}
		host, port = h, number
	}
	if host == "" || net.ParseIP(host) == nil && !ValidHostName(host) {
		return nil, ErrBadRelay
	}
	return &tailcfg.DERPNode{Name: "own", RegionID: ownRegion, HostName: host, DERPPort: port}, nil
}

func sameNode(one, two *tailcfg.DERPNode) bool {
	return one.HostName == two.HostName && one.DERPPort == two.DERPPort
}

// SameAs reports whether two relays are one relay: the same nodes, each with its host and port, in the same order
// (HMD-077). The hub address holds the nodes in that order.
func (r Relay) SameAs(other Relay) bool {
	if r.region == nil || other.region == nil {
		return r.region == nil && other.region == nil
	}
	return slices.EqualFunc(r.region.Nodes, other.region.Nodes, sameNode)
}

// ValidHostName reports whether a text can be a host name.
func ValidHostName(host string) bool {
	if host == "" || len(host) > 253 {
		return false
	}
	for _, r := range host {
		letter := r >= 'a' && r <= 'z' || r >= 'A' && r <= 'Z' || r >= '0' && r <= '9'
		if !letter && r != '-' && r != '.' {
			return false
		}
	}
	return true
}

// Relay is a hub's relay region; the hub address contains it, so a hub saves it to keep its address (LNK-001).
// The zero value means not chosen yet: the hub then takes the nearest region of the default map.
type Relay struct{ region *tailcfg.DERPRegion }

// IsZero reports whether no relay was chosen.
func (r Relay) IsZero() bool { return r.region == nil }

// Name is the relay's name for the operator, or "" when no relay was chosen.
func (r Relay) Name() string {
	if r.region == nil {
		return ""
	}
	return r.region.RegionCode
}

// RegionName is the name of the relay's region for the operator: its name in the relay map, or its code when no
// name is known (TRL-002). It is "" when no relay was chosen.
func (r Relay) RegionName() string {
	if r.region == nil {
		return ""
	}
	return cmp.Or(r.region.RegionName, r.region.RegionCode)
}

// NamedFrom gives the relay with the name of its region in the relay map at mapURL, "" for Tailcat's default map,
// found by its first node (TRL-002). The hub address holds no name, so the hub reads it from the map. A relay that
// has a name, an own relay, a relay whose node is an IP address and a map that cannot be read stay as they are.
func (r Relay) NamedFrom(ctx context.Context, mapURL string) Relay {
	first, unnamed := r.unnamedNode()
	if !unnamed {
		return r
	}
	options := []any{tailcat.ExpandForServer}
	if mapURL != "" {
		options = append(options, tailcat.DERPMapURL(mapURL))
	}
	relayMap, err := tailcat.FetchDERPMap(ctx, options...)
	if err != nil {
		return r
	}
	for _, region := range relayMap.Regions {
		if region == nil || region.RegionName == "" {
			continue
		}
		if slices.ContainsFunc(region.Nodes, func(node *tailcfg.DERPNode) bool { return node != nil && sameNode(node, first) }) {
			named := *r.region
			named.RegionName = region.RegionName
			return Relay{&named}
		}
	}
	return r
}

// unnamedNode is the first node of a shared relay with no name, which a public relay map names by its host.
func (r Relay) unnamedNode() (*tailcfg.DERPNode, bool) {
	if r.Kind() != SharedKind || r.region.RegionName != "" {
		return nil, false
	}
	for _, node := range r.region.Nodes {
		if node != nil && !node.STUNOnly {
			return node, net.ParseIP(node.HostName) == nil
		}
	}
	return nil, false
}

// The two kinds of relay (HMD-083).
const (
	// OwnKind is a relay that the hub was given.
	OwnKind = "own"
	// SharedKind is a relay of the map of shared relays.
	SharedKind = "shared"
)

// Kind is who runs the relay, or "" when no relay was chosen.
func (r Relay) Kind() string {
	switch {
	case r.region == nil:
		return ""
	case r.region.RegionID == ownRegion:
		return OwnKind
	default:
		return SharedKind
	}
}

// Nodes are the nodes of the relay, each as a host name, with its port when that is not 443, in the order
// that a device tries them (HMD-077). A node that answers STUN only carries no traffic and is left out.
func (r Relay) Nodes() []string {
	if r.region == nil {
		return nil
	}
	var nodes []string
	for _, node := range r.region.Nodes {
		switch {
		case node.STUNOnly:
		case node.DERPPort == 0 || node.DERPPort == 443:
			nodes = append(nodes, node.HostName)
		default:
			nodes = append(nodes, net.JoinHostPort(node.HostName, strconv.Itoa(node.DERPPort)))
		}
	}
	return nodes
}

// MarshalJSON gives the form that a state file holds.
func (r Relay) MarshalJSON() ([]byte, error) { return json.Marshal(r.region) }

// UnmarshalJSON reads the form that MarshalJSON gives.
func (r *Relay) UnmarshalJSON(text []byte) error {
	var region *tailcfg.DERPRegion
	if err := json.Unmarshal(text, &region); err != nil {
		return err
	}
	r.region = region
	return nil
}
