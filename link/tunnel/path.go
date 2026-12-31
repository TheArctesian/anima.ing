package tunnel

import "time"

// PathKind says how the traffic of one device reaches the hub (LNK-006).
type PathKind string

// The kinds of path.
const (
	PathDirect  PathKind = "direct"
	PathRelayed PathKind = "relayed"
	PathNone    PathKind = "none"
)

// Path is the state of the link between one device and the hub.
type Path struct {
	Kind PathKind
	// Relay is the name of the relay's region, or its code when the hub knows no name (TRL-002). Only the hub knows it.
	Relay string
	// Latency is the round trip of the last ping. Only the device measures it.
	Latency time.Duration
}

// Peer is what the hub side knows of one device (LNK-006, LNK-019).
type Peer struct {
	Path Path
	// Sent and Received are the bytes to and from the device since the tunnel last met it; they start again at
	// zero when the device connects again.
	Sent, Received int64
	// Handshake is the time of the last handshake with the device; zero when none.
	Handshake time.Time
}
