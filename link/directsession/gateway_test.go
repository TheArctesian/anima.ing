package directsession_test

import (
	"bytes"
	"context"
	"encoding/binary"
	"fmt"
	"io"
	"net"
	"net/http"
	"os"
	"strings"
	"testing"
	"time"

	"github.com/coder/websocket"

	"github.com/TheArctesian/anima/link/directsession"
	"github.com/TheArctesian/anima/link/tunnel"
)

// gatewayEnv names a built `anima-gateway`. The other tests use a stand-in for it, and the tests of the gateway use a
// stand-in for this link: only this test has the two programs.
const gatewayEnv = "ANIMA_TEST_GATEWAY"

const (
	sessionToken = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"
	openLine     = `{"type":"open","port":5900,"policy":{"desktop":"vnc","view_only":false,"picture":"drawn",` +
		`"transfer":{"upload":true,"download":true,"copy":true,"paste":true},"microphone":false,"shared_drive":false},` +
		`"display":{"width":64,"height":48,"dpi":96},"timezone":"UTC","name":"operator","values":{"hostname":"192.0.2.1","password":"secret12"}}` + "\n"
	screenWidth, screenHeight = 64, 48
)

func TestDRS008TheRealGatewayShowsThisDeviceAndReleasesTheKeys(t *testing.T) {
	gateway := os.Getenv(gatewayEnv)
	if gateway == "" {
		t.Skipf("set %s to the path of a built anima-gateway", gatewayEnv)
	}
	key := tunnel.NewPrivateKey()
	device := showWith(t, key.Public(), &directsession.Shown{Gateway: gateway})
	near, _ := view(t, key, device.address)
	tunnelled := dialTunnel(t, near)
	if line := device.line(t); !strings.Contains(line, `"type":"redeem"`) || strings.Contains(line, sessionToken) {
		t.Fatalf("the device said %q, want the hash of the ticket", line)
	}
	if _, err := io.WriteString(device.control, openLine); err != nil {
		t.Fatal(err)
	}
	heard := make(chan string, 16)
	go serveScreen(within(t, limit, "connection to the display", device.displays), heard)
	socket := within(t, limit, "tunnel", tunnelled)
	device.says(t, `{"type":"opened"}`)

	receives(t, socket, "5.cfill,2.14,1.0,3.128,3.128,3.128,")
	if err := socket.Write(t.Context(), websocket.MessageText, []byte("3.key,5.65293,1.1;")); err != nil {
		t.Fatal(err)
	}
	if got := within(t, limit, "key", heard); got != "key 65293 1" {
		t.Fatalf("the display heard %q", got)
	}
	device.control.Close()
	if got := within(t, atOnce, "release of the key", heard); got != "key 65293 0" {
		t.Fatalf("the display heard %q", got)
	}
	for {
		if _, _, err := socket.Read(t.Context()); err != nil {
			if code := websocket.CloseStatus(err); code != websocket.StatusGoingAway {
				t.Fatalf("the client got %v, want the close code 1001", err)
			}
			return
		}
	}
}

// dialTunnel opens the tunnel of the client on `near`. The answer comes only after the hub opened the session.
func dialTunnel(t *testing.T, near net.Conn) <-chan *websocket.Conn {
	t.Helper()
	opened := make(chan *websocket.Conn, 1)
	client := &http.Client{Transport: &http.Transport{DialContext: func(context.Context, string, string) (net.Conn, error) { return near, nil }}}
	go func() {
		socket, _, err := websocket.Dial(t.Context(), "ws://127.0.0.1/tunnel?token="+sessionToken,
			&websocket.DialOptions{HTTPClient: client, Subprotocols: []string{"guacamole"}})
		if err != nil {
			t.Errorf("the tunnel did not open: %v", err)
			return
		}
		socket.SetReadLimit(1 << 20)
		opened <- socket
	}()
	return opened
}

func receives(t *testing.T, socket *websocket.Conn, instruction string) {
	t.Helper()
	ctx, stop := context.WithTimeout(t.Context(), limit)
	defer stop()
	for {
		_, message, err := socket.Read(ctx)
		if err != nil {
			t.Fatalf("no %q from the device: %v", instruction, err)
		}
		if bytes.Contains(message, []byte(instruction)) {
			return
		}
	}
}

// serveScreen is a VNC server (RFC 6143) that takes each password. It draws one grey screen and says which keys it hears.
func serveScreen(viewer net.Conn, heard chan<- string) {
	defer viewer.Close()
	_ = viewer.SetDeadline(time.Now().Add(2 * limit))
	take := func(count int) []byte {
		got := make([]byte, count)
		if _, err := io.ReadFull(viewer, got); err != nil {
			return nil
		}
		return got
	}
	_, _ = io.WriteString(viewer, "RFB 003.008\n")
	take(12)
	_, _ = viewer.Write([]byte{1, 2})
	take(1)
	_, _ = viewer.Write(make([]byte, 16))
	take(16)
	_, _ = viewer.Write([]byte{0, 0, 0, 0})
	take(1)
	format := []byte{32, 24, 0, 1, 0, 255, 0, 255, 0, 255, 16, 8, 0, 0, 0, 0}
	name := "test"
	_, _ = viewer.Write(append(append([]byte{0, screenWidth, 0, screenHeight}, format...), append([]byte{0, 0, 0, byte(len(name))}, name...)...))
	for {
		kind := take(1)
		if kind == nil {
			return
		}
		switch kind[0] {
		case 0:
			take(19)
		case 2:
			take(4 * int(binary.BigEndian.Uint16(take(3)[1:])))
		case 3:
			if whole := take(9)[0] == 0; whole {
				rectangle := []byte{0, 0, 0, 1, 0, 0, 0, 0, 0, screenWidth, 0, screenHeight, 0, 0, 0, 0}
				_, _ = viewer.Write(append(rectangle, bytes.Repeat([]byte{128}, 4*screenWidth*screenHeight)...))
			}
		case 4:
			key := take(7)
			heard <- fmt.Sprintf("key %d %d", binary.BigEndian.Uint32(key[3:]), key[0])
		case 5:
			take(5)
		default:
			return
		}
	}
}
