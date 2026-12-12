package devicelink_test

import (
	"bufio"
	"context"
	"errors"
	"io"
	"net/http"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/devicelink"
	"github.com/TheArctesian/anima/link/dial"
)

func TestPairedHubCanCheckAndroidNode(t *testing.T) {
	s := newSite(t)
	hub := s.startHub(t)
	cfg := devicelink.Config{Identity: s.device, Listen: "127.0.0.1:0", Keepalive: time.Second}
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
	if _, _, err := hub.Open(ctx, address, 22); !errors.Is(err, dial.ErrRefused) {
		t.Fatalf("unexpected SSH grant: %v", err)
	}
	stream, release, err := hub.Open(ctx, address, 47101)
	if err != nil {
		t.Fatal(err)
	}
	defer release()
	defer stream.Close()
	_ = stream.SetDeadline(time.Now().Add(10 * time.Second))
	if _, err := io.WriteString(stream, "GET /health HTTP/1.1\r\nHost: node\r\n\r\n"); err != nil {
		t.Fatal(err)
	}
	res, err := http.ReadResponse(bufio.NewReader(stream), nil)
	if err != nil {
		t.Fatal(err)
	}
	defer res.Body.Close()
	if res.StatusCode != http.StatusNoContent {
		t.Fatalf("got %s", res.Status)
	}
}
