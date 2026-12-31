package wake

import (
	"context"
	"errors"
	"net"
	"net/netip"
	"syscall"
	"time"
)

const sendLimit = time.Second

// udp sends each packet from a socket on the address of its interface, so that it leaves through that interface.
type udp struct{}

func (udp) Send(packet []byte, to Target) error {
	config := net.ListenConfig{Control: func(_, _ string, raw syscall.RawConn) error { return prepare(raw, to) }}
	conn, err := config.ListenPacket(context.Background(), "udp4", net.JoinHostPort(to.Source.String(), "0"))
	if err != nil {
		return err
	}
	defer conn.Close()
	_ = conn.SetWriteDeadline(time.Now().Add(sendLimit))
	_, err = conn.WriteTo(packet, net.UDPAddrFromAddrPort(netip.AddrPortFrom(to.To, port)))
	return err
}

func prepare(raw syscall.RawConn, to Target) error {
	var set error
	err := raw.Control(func(fd uintptr) {
		set = allowBroadcast(fd)
		if set == nil && to.Limited {
			set = bindInterface(fd, to)
		}
	})
	return errors.Join(err, set)
}
