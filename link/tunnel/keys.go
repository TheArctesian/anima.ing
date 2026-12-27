// Package tunnel is the encrypted transport of the link, and the only package that imports Tailcat (one-click plan S1).
package tunnel

import (
	"crypto/hkdf"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"log/slog"

	"github.com/TheArctesian/anima/link/redacted"
	"github.com/tailscale/tailcat"
	"tailscale.com/tailcfg"
	"tailscale.com/types/key"
)

// ErrBadKey means that a text is not a key. It omits the text, which can be a damaged secret (LNK-008).
var ErrBadKey = errors.New("tunnel: the text is not a key")

// PrivateKey is the secret identity of a hub or a device.
type PrivateKey struct {
	redacted.Secret
	node key.NodePrivate
}

// NewPrivateKey makes a new identity.
func NewPrivateKey() PrivateKey { return PrivateKey{node: key.NewNode()} }

// PrivateKeyFromSeed makes the key that 32 secret bytes give; an invite code gives a temporary key so (LNK-003).
func PrivateKeyFromSeed(seed [32]byte) PrivateKey {
	// The form of a Curve25519 private key.
	seed[0] &= 248
	seed[31] = (seed[31] & 127) | 64
	k, err := ParsePrivateKey("privkey:" + hex.EncodeToString(seed[:]))
	if err != nil {
		panic("tunnel: a seed of 32 bytes always gives a key")
	}
	return k
}

// ParsePrivateKey reads the text that Reveal gives.
func ParsePrivateKey(text string) (PrivateKey, error) {
	var k PrivateKey
	if k.node.UnmarshalText([]byte(text)) != nil || k.node.IsZero() {
		return PrivateKey{}, ErrBadKey
	}
	return k, nil
}

// Reveal gives the key as text, for the state file only.
func (k PrivateKey) Reveal() string {
	text, _ := k.node.MarshalText() // never fails for a key
	return string(text)
}

// IsZero reports whether the key was never set.
func (k PrivateKey) IsZero() bool { return k.node.IsZero() }

// checkKeyLabel separates the check key from each other use of the secret of a hub.
const checkKeyLabel = "anima link relay check key v1"

// CheckKey is the key that a hub uses for the start check of its relay. It follows one way from the private
// key, so it is the same at each start and a relay can know it before the check connects (HMD-095).
func (k PrivateKey) CheckKey() PrivateKey {
	seed, err := hkdf.Key(sha256.New, []byte(k.Reveal()), nil, checkKeyLabel, 32)
	if err != nil {
		panic("tunnel: HKDF with SHA-256 gives 32 bytes")
	}
	return PrivateKeyFromSeed([32]byte(seed))
}

// Public returns the key that a hub puts in its list of permitted devices.
func (k PrivateKey) Public() DeviceKey { return DeviceKey{k.node.Public()} }

// DeviceKey is the public key of a hub or a device. It prints and logs as its fingerprint (LNK-008).
type DeviceKey struct{ node key.NodePublic }

// IsZero reports whether the key was never set.
func (k DeviceKey) IsZero() bool { return k.node.IsZero() }

// Fingerprint is a short name for the key that is safe in a log.
func (k DeviceKey) Fingerprint() string {
	sum := sha256.Sum256(k.node.AppendTo(nil))
	return hex.EncodeToString(sum[:4])
}

// String is the fingerprint.
func (k DeviceKey) String() string { return k.Fingerprint() }

// LogValue is the fingerprint.
func (k DeviceKey) LogValue() slog.Value { return slog.StringValue(k.Fingerprint()) }

// MarshalText gives the form that the list of permitted devices holds.
func (k DeviceKey) MarshalText() ([]byte, error) { return k.node.MarshalText() }

// UnmarshalText reads the form that MarshalText gives.
func (k *DeviceKey) UnmarshalText(text []byte) error {
	if k.node.UnmarshalText(text) != nil {
		return ErrBadKey
	}
	return nil
}

// PresharedKey is the second secret of a hub. It is part of the hub address.
type PresharedKey struct {
	redacted.Secret
	psk tailcat.PresharedKey
}

// NewPresharedKey makes a new random pre-shared key.
func NewPresharedKey() PresharedKey { return PresharedKey{psk: tailcat.NewPresharedKey()} }

// ParsePresharedKey reads the text that Reveal gives.
func ParsePresharedKey(text string) (PresharedKey, error) {
	var k PresharedKey
	if k.psk.UnmarshalText([]byte(text)) != nil || k.psk.IsZero() {
		return PresharedKey{}, ErrBadKey
	}
	return k, nil
}

// Reveal gives the key as text, for the state file only.
func (k PresharedKey) Reveal() string {
	text, _ := k.psk.MarshalText() // never fails for a key
	return string(text)
}

// IsZero reports whether the key was never set.
func (k PresharedKey) IsZero() bool { return k.psk.IsZero() }

// Address is what a device needs to find and authenticate a hub: the hub's
// public key, its pre-shared key and its relay.
type Address struct {
	redacted.Secret
	text tailcat.Addr
}

// ParseAddress reads the text that Reveal gives.
func ParseAddress(text string) (Address, error) {
	if _, err := tailcat.ParseAddr(tailcat.Addr(text)); err != nil {
		// The cause is dropped: it can quote the address.
		return Address{}, ErrBadAddress
	}
	return Address{text: tailcat.Addr(text)}, nil
}

// Reveal gives the address as text, for the state file and for the operator.
func (a Address) Reveal() string { return string(a.text) }

// IsZero reports whether the address was never set.
func (a Address) IsZero() bool { return a.text == "" }

// Relay gives the enrolled hub's relay for a temporary exit.
func (a Address) Relay() Relay {
	address, err := tailcat.ParseAddr(a.text)
	if err != nil || len(address.Region) == 0 {
		return Relay{}
	}
	return Relay{address.Region[0]}
}

// Through gives the same keys on relay in place of the relay of the address. The other computer writes an address, so
// it must not choose which relay this computer connects to (K4 Section 15.1).
func (a Address) Through(relay Relay) (Address, error) {
	address, err := tailcat.ParseAddr(a.text)
	if err != nil || relay.IsZero() {
		return Address{}, ErrBadAddress
	}
	address.Region, address.RegionID = []*tailcfg.DERPRegion{relay.region}, 0
	return Address{text: address.Addr()}, nil
}

// HubFingerprint identifies the authenticated hub across relay changes.
// It uses the full public-key digest and contains no part of the pre-shared key.
func (a Address) HubFingerprint() string {
	address, err := tailcat.ParseAddr(a.text)
	if err != nil {
		return ""
	}
	sum := sha256.Sum256(address.ServerPublic.AppendTo(nil))
	return hex.EncodeToString(sum[:])
}

// SameHub reports whether two addresses differ only in relay. A device moves only to such an address,
// because a new address can come from DNS, which anybody can answer (LNK-007).
func (a Address) SameHub(b Address) bool {
	one, errOne := tailcat.ParseAddr(a.text)
	other, errOther := tailcat.ParseAddr(b.text)
	if errOne != nil || errOther != nil {
		return false
	}
	return one.ServerPublic.Equal(other.ServerPublic) &&
		one.ServerDiscoPublic.Equal(other.ServerDiscoPublic) &&
		one.PresharedKey.Equal(other.PresharedKey) && !one.PresharedKey.IsZero()
}
