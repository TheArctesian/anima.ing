package identity

import (
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
)

// Move is what a hub keeps of a move that it makes by itself to the relay that its link is given (HMD-079 to HMD-081).
// Package relaymove has the rules. The zero value means that no move waits and that none is remembered.
type Move struct {
	// Announced is when the hub began to announce the given relay, which is NextRelay; zero when no such move waits.
	Announced time.Time `json:"announced,omitzero"`
	// Switched is when the hub took a new relay. Before is the relay it left, kept until a device answers on the new one.
	Switched time.Time    `json:"switched,omitzero"`
	Before   tunnel.Relay `json:"before,omitzero"`
	// Landed means that the hub link started on the new relay.
	Landed bool `json:"landed,omitempty"`
	// Failed are the times of the starts that failed on the new relay.
	Failed []time.Time `json:"failed,omitempty"`
	// Refused is the relay that the hub went back from, at RefusedAt.
	Refused   tunnel.Relay `json:"refused,omitzero"`
	RefusedAt time.Time    `json:"refusedAt,omitzero"`
	// Events are the last steps of the moves, oldest first.
	Events []MoveEvent `json:"events,omitempty"`
}

// MoveEvent is one step of a move. From and To are relay names, never a hub address (LNK-008).
type MoveEvent struct {
	At   time.Time `json:"at"`
	Step string    `json:"step"`
	From string    `json:"from"`
	To   string    `json:"to"`
}
