package directsession

import (
	"bufio"
	"context"
	"crypto/rand"
	"crypto/subtle"
	"encoding/hex"
	"net"
	"strconv"
	"strings"
	"sync"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
)

const (
	secretBytes = 32
	// maxRequest is more than the longest request: a word, the secret and a port.
	maxRequest = 128
	// drainLimit is how long the last bytes of the program, such as the release of a held key, may take to arrive.
	drainLimit = time.Second
	// opened is the answer to a request that the link did. It closes the connection of each other request.
	opened = "ok\n"
)

// door is the loopback port where the gateway program of one session gets its connections: "viewer <secret>" is
// the stream of the other computer, and "display <secret> <port>" a connection to a display server of this one.
type door struct {
	listener net.Listener
	secret   string
	viewers  net.Listener
	display  Display
	sameUser func(net.Conn) error
	ctx      context.Context
	stop     context.CancelFunc
	giving   sync.WaitGroup
}

// opening is the first line that the gateway program reads.
type opening struct {
	Listen string `json:"listen"`
	Secret string `json:"secret"`
}

func openDoor(viewers net.Listener, display Display, sameUser func(net.Conn) error) (*door, error) {
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return nil, err
	}
	secret := make([]byte, secretBytes)
	_, _ = rand.Read(secret)
	ctx, stop := context.WithCancel(context.Background())
	d := &door{
		listener: listener, secret: hex.EncodeToString(secret), viewers: viewers, display: display, sameUser: sameUser,
		ctx: ctx, stop: stop,
	}
	d.giving.Go(d.accept)
	return d, nil
}

func (d *door) opening() opening {
	return opening{Listen: d.listener.Addr().String(), Secret: d.secret}
}

// close ends each connection that the door gave, after the last bytes of the program have left it.
func (d *door) close() {
	d.listener.Close()
	d.viewers.Close()
	force := time.AfterFunc(drainLimit, d.stop)
	defer force.Stop()
	d.giving.Wait()
	d.stop()
}

func (d *door) accept() {
	for {
		near, err := d.listener.Accept()
		if err != nil {
			return
		}
		d.giving.Go(func() { d.give(near) })
	}
}

func (d *door) give(near net.Conn) {
	defer near.Close()
	if d.sameUser != nil && d.sameUser(near) != nil {
		return
	}
	far, release, err := d.open(near)
	if err != nil {
		return
	}
	defer release()
	defer far.Close()
	stop := context.AfterFunc(d.ctx, func() {
		near.Close()
		far.Close()
	})
	defer stop()
	if _, err := near.Write([]byte(opened)); err != nil {
		return
	}
	tunnel.Join(near, far)
}

func (d *door) open(near net.Conn) (net.Conn, func(), error) {
	_ = near.SetReadDeadline(time.Now().Add(lineLimit))
	// The program waits for the answer before it sends more, so the reader holds nothing of the stream.
	line, err := bufio.NewReaderSize(near, maxRequest).ReadSlice('\n')
	if err != nil {
		return nil, nil, errRequest
	}
	_ = near.SetReadDeadline(time.Time{})
	fields := strings.Split(strings.TrimSuffix(string(line), "\n"), " ")
	if len(fields) < 2 || subtle.ConstantTimeCompare([]byte(fields[1]), []byte(d.secret)) != 1 {
		return nil, nil, errRequest
	}
	switch {
	case fields[0] == "viewer" && len(fields) == 2:
		return d.viewer()
	case fields[0] == "display" && len(fields) == 3:
		port, err := strconv.ParseUint(fields[2], 10, 16)
		if err != nil {
			return nil, nil, errRequest
		}
		return d.display(d.ctx, uint16(port))
	default:
		return nil, nil, errRequest
	}
}

// viewer waits for the stream of the other computer. There is one: the tunnel refuses each stream after it.
func (d *door) viewer() (net.Conn, func(), error) {
	stream, err := d.viewers.Accept()
	d.viewers.Close()
	return stream, func() {}, err
}
