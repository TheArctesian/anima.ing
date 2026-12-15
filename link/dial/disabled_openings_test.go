package dial_test

import (
	"context"
	"errors"
	"net"
	"sync/atomic"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/dial"
	"github.com/TheArctesian/anima/link/workspaceauth"
	"github.com/TheArctesian/anima/link/workspacepreview"
)

type disabledOpening struct {
	name string
	env  string
	open func(ctx context.Context, b *bench, port int) (net.Conn, func(), error)
}

var disabledOpenings = []disabledOpening{
	{"workspace preview", "ANIMA_MANAGED_PREVIEWS", func(ctx context.Context, b *bench, port int) (net.Conn, func(), error) {
		now := time.Now()
		return b.desk.OpenPreview(ctx, theDevice, workspacepreview.Open{
			Binding: workspacepreview.Binding{
				Endpoint:   "11111111-1111-4111-8111-111111111111",
				Principal:  "22222222-2222-4222-8222-222222222222",
				Grant:      "33333333-3333-4333-8333-333333333333",
				Workspace:  "44444444-4444-4444-8444-444444444444",
				Generation: 2,
				Port:       uint16(port),
				ExpiresAt:  uint64(now.Add(time.Minute).Unix()),
			},
			ValidUntil: now.Add(10 * time.Second),
		}, b.ask)
	}},
	{"provider login", "ANIMA_MANAGED_PROVIDER_LOGIN", func(ctx context.Context, b *bench, _ int) (net.Conn, func(), error) {
		now := time.Now()
		return b.desk.OpenProvider(ctx, theDevice, workspaceauth.Login{
			Session:    "11111111-1111-4111-8111-111111111111",
			Principal:  "22222222-2222-4222-8222-222222222222",
			Workspace:  "33333333-3333-4333-8333-333333333333",
			Generation: 2,
			Provider:   "codex",
			ValidUntil: now.Add(10 * time.Second),
			ExpiresAt:  now.Add(time.Minute),
		}, b.ask)
	}},
}

func (c disabledOpening) requireRefused(t *testing.T) {
	t.Helper()
	t.Setenv(c.env, "0")
	port, connections := echo(t)
	var hostPolicyCalls atomic.Int32
	b := newBench(t, func(uint16) bool {
		hostPolicyCalls.Add(1)
		return true
	})
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	stream, release, err := c.open(ctx, b, port)
	if release != nil {
		defer release()
	}
	if stream != nil {
		stream.Close()
		t.Fatal("disabled opening returned a stream")
	}
	if !errors.Is(err, dial.ErrRefused) {
		t.Fatalf("want refusal, got %v", err)
	}
	if hostPolicyCalls.Load() != 0 || connections.Load() != 0 {
		t.Fatal("disabled opening consulted or connected to the host port")
	}
}

func TestDisabledManagedOpeningsAreRefusedWithoutHostPortAccess(t *testing.T) {
	for _, c := range disabledOpenings {
		t.Run(c.name, c.requireRefused)
	}
}
