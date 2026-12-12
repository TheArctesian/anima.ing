package devicelink_test

import (
	"bufio"
	"context"
	"encoding/binary"
	"errors"
	"io"
	"net"
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/devicelink"
	"github.com/TheArctesian/anima/link/dial"
)

func socket(t *testing.T, path string) net.Listener {
	t.Helper()
	listener, err := net.Listen("unix", path)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { listener.Close() })
	return listener
}

func TestPairedAndroidWorkload(t *testing.T) {
	s := newSite(t)
	hub := s.startHub(t)
	dir, err := os.MkdirTemp("/tmp", "wr-*")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(dir) })
	cfg := devicelink.Config{Identity: s.device, Listen: "127.0.0.1:0", Keepalive: time.Second, DaemonSocket: socket(t, filepath.Join(dir, "metrics-me.sock"))}
	devicelink.EnableAndroidNode(&cfg)
	device, err := devicelink.Start(cfg)
	if err != nil {
		t.Fatal(err)
	}
	defer device.Close()
	s.seenBy(t, hub, 30*time.Second)
	address, _ := s.permitted.AddressOf(s.device.Key.Public())
	ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
	defer cancel()
	if _, _, err := hub.Open(ctx, address, 47102); !errors.Is(err, dial.ErrClosed) {
		t.Fatalf("stopped workload: %v", err)
	}
	worker := socket(t, filepath.Join(dir, "work-me.sock"))
	stream, release, err := hub.Open(ctx, address, 47102)
	if err != nil {
		t.Fatal(err)
	}
	defer release()
	defer stream.Close()
	_ = stream.SetDeadline(time.Now().Add(10 * time.Second))
	peer, err := worker.Accept()
	if err != nil {
		t.Fatal(err)
	}
	defer peer.Close()
	_ = peer.SetDeadline(time.Now().Add(5 * time.Second))
	if _, err := io.WriteString(stream, "PUT /v1/store/sample HTTP/1.1\r\nHost: node\r\nContent-Length: 3\r\n\r\nabc"); err != nil {
		t.Fatal(err)
	}
	frame := make([]byte, 15)
	if _, err := io.ReadFull(peer, frame); err != nil || string(frame) != "P\x06\x00\x00\x00\x03sampleabc" {
		t.Fatalf("bad worker frame %q: %v", frame, err)
	}
	if _, err := peer.Write(binary.BigEndian.AppendUint32([]byte{0, 204}, 0)); err != nil {
		t.Fatal(err)
	}
	res, err := http.ReadResponse(bufio.NewReader(stream), nil)
	if err != nil {
		t.Fatal(err)
	}
	defer res.Body.Close()
	if res.StatusCode != 204 {
		t.Fatalf("got %s", res.Status)
	}
}

// A synchronous writer must also get the rejection when it sends the whole body.
func TestWorkloadRejectsLargeWrite(t *testing.T) {
	dir, err := os.MkdirTemp("/tmp", "wr-*")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(dir) })
	cfg := devicelink.Config{DaemonSocket: socket(t, filepath.Join(dir, "metrics-me.sock"))}
	devicelink.EnableAndroidNode(&cfg)
	socket(t, filepath.Join(dir, "work-me.sock"))
	conn, err := cfg.Service(47102)
	if err != nil {
		t.Fatal(err)
	}
	defer conn.Close()
	_ = conn.SetDeadline(time.Now().Add(2 * time.Second))
	if _, err := io.WriteString(conn, "PUT /v1/store/key HTTP/1.1\r\nHost: node\r\nContent-Length: 65537\r\n\r\n"+strings.Repeat("x", 65537)); err != nil {
		t.Fatal(err)
	}
	response, err := http.ReadResponse(bufio.NewReader(conn), nil)
	if err != nil {
		t.Fatal(err)
	}
	defer response.Body.Close()
	if response.StatusCode != 413 {
		t.Fatalf("unexpected response: %d", response.StatusCode)
	}
}
