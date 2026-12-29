// Package wake sends a Wake-on-LAN packet for a computer on the local network of this device (TRL-004).
//
// The packet goes by UDP to port 9 of the broadcast address of each physical IPv4 interface, and to
// 255.255.255.255 on that interface where the system lets a socket name its interface. On Windows a virtual
// adapter that carries the IPv4 default route, such as a Hyper-V external switch, is also used (TRL-036). It never
// goes through a loopback, tunnel, bridge, veth, Docker or link-local interface, nor to 100.64.0.0/10,
// 198.18.0.0/15 or 169.254.0.0/16.
package wake

import (
	"encoding/hex"
	"errors"
)

// ErrNotSent means that no packet went out: this computer has no usable interface, or each send failed.
var ErrNotSent = errors.New("wake: no Wake-on-LAN packet could be sent from this computer")

// port is the UDP port of the packet (the discard port).
const port = 9

// MAC is the hardware address of the computer to wake.
type MAC [6]byte

// ParseMAC reads six lower-case hex pairs joined by ':', for example 00:1a:2b:3c:4d:5e.
func ParseMAC(text string) (MAC, bool) {
	var mac MAC
	if len(text) != 17 {
		return mac, false
	}
	for i := range mac {
		pair := text[3*i : 3*i+2]
		if i < 5 && text[3*i+2] != ':' || !lowerHex(pair) {
			return MAC{}, false
		}
		_, _ = hex.Decode(mac[i:i+1], []byte(pair))
	}
	return mac, true
}

func lowerHex(pair string) bool {
	for _, c := range []byte(pair) {
		if (c < '0' || c > '9') && (c < 'a' || c > 'f') {
			return false
		}
	}
	return true
}

// String is the form that ParseMAC reads.
func (m MAC) String() string {
	text := make([]byte, 0, 17)
	for i, octet := range m {
		if i > 0 {
			text = append(text, ':')
		}
		text = hex.AppendEncode(text, []byte{octet})
	}
	return string(text)
}

// Packet is the magic packet: six bytes 0xff, then the MAC 16 times, 102 bytes.
func (m MAC) Packet() []byte {
	packet := make([]byte, 0, 6+16*len(m))
	packet = append(packet, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff)
	for range 16 {
		packet = append(packet, m[:]...)
	}
	return packet
}

// Sender sends one packet to one target.
type Sender interface {
	Send(packet []byte, to Target) error
}

// SendTo sends the packet for mac to each target of the usable interfaces and returns how many went out.
func SendTo(mac MAC, interfaces []Interface, sender Sender) (sent int) {
	packet := mac.Packet()
	for _, target := range targets(interfaces) {
		if sender.Send(packet, target) == nil {
			sent++
		}
	}
	return sent
}

// Broadcast sends the packet for mac on the local networks of this computer. It returns ErrNotSent when no packet went out.
func Broadcast(mac MAC) error {
	interfaces, err := System()
	if err != nil || SendTo(mac, interfaces, udp{}) == 0 {
		return ErrNotSent
	}
	return nil
}
