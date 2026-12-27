// Package testgateway stands in for the program `anima-gateway direct` in the tests of the link: it speaks the
// child's side of contracts/tunnel.md Section 15 and carries the bytes as they are.
package testgateway

import (
	"bufio"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"os"

	"github.com/TheArctesian/anima/link/tunnel"
)

// The lines that the program writes on the control stream.
const (
	Redeem = `{"type":"redeem"}`
	Opened = `{"type":"opened"}`
	Closed = `{"type":"ended","cause":"closed"}`
	Ended  = `{"type":"ended","cause":"ended"}`
)

// Release is what the program sends to the display at the end, in place of the release of a held key.
const Release = "release"

// Open is the line of the hub. Secret, when it is set, replaces the secret of the door.
type Open struct {
	Port   uint16 `json:"port"`
	Secret string `json:"secret,omitempty"`
}

// Asked reports whether this process is the program: a test binary then calls Run in place of its tests.
func Asked() bool { return len(os.Args) == 2 && os.Args[1] == "direct" }

// Offered reads the first line of a control stream: the address that the device made for the session.
func Offered(control *bufio.Reader) (tunnel.Address, error) {
	line, err := control.ReadBytes('\n')
	if err != nil {
		return tunnel.Address{}, err
	}
	var offer struct{ Type, Address string }
	if err := json.Unmarshal(line, &offer); err != nil {
		return tunnel.Address{}, err
	}
	if offer.Type != "offer" {
		return tunnel.Address{}, fmt.Errorf("the first line is of the type %q, want offer", offer.Type)
	}
	return tunnel.ParseAddress(offer.Address)
}

type door struct{ Listen, Secret string }

// Run is the program. It returns at the end of the session.
func Run() {
	lines := bufio.NewReader(os.Stdin)
	var link door
	if !read(lines, &link) {
		return
	}
	viewer := link.ask("viewer " + link.Secret)
	if viewer == nil {
		return
	}
	defer viewer.Close()
	fmt.Println(Redeem)
	var open Open
	if !read(lines, &open) {
		return
	}
	if open.Secret == "" {
		open.Secret = link.Secret
	}
	display := link.ask(fmt.Sprintf("display %s %d", open.Secret, open.Port))
	if display == nil {
		fmt.Println(Closed)
		return
	}
	defer display.Close()
	fmt.Println(Opened)
	over := make(chan struct{}, 3)
	carry := func(to io.Writer, from io.Reader) {
		_, _ = io.Copy(to, from)
		over <- struct{}{}
	}
	go carry(display, viewer)
	go carry(viewer, display)
	go carry(io.Discard, lines)
	<-over
	_, _ = io.WriteString(display, Release)
	fmt.Println(Ended)
}

func read(lines *bufio.Reader, value any) bool {
	line, err := lines.ReadBytes('\n')
	return err == nil && json.Unmarshal(line, value) == nil
}

// ask gives the connection of a request, or nil when the link closed it.
func (d door) ask(request string) net.Conn {
	conn, err := net.Dial("tcp", d.Listen)
	if err != nil {
		return nil
	}
	answer := make([]byte, len("ok\n"))
	if _, err := io.WriteString(conn, request+"\n"); err == nil {
		if _, err := io.ReadFull(conn, answer); err == nil && string(answer) == "ok\n" {
			return conn
		}
	}
	conn.Close()
	return nil
}
