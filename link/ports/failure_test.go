package ports_test

import (
	"context"
	"errors"
	"fmt"
	"net"
	"os"
	"path/filepath"
	"slices"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/ports"
	"github.com/TheArctesian/anima/link/testpath"
)

func closedPort(t *testing.T) string {
	t.Helper()
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	address := listener.Addr().String()
	listener.Close()
	return address
}

func TestALocalFailureHasAFixedReason(t *testing.T) {
	_, refused := net.Dial("tcp", closedPort(t))
	ctx, cancel := context.WithTimeout(context.Background(), time.Nanosecond)
	defer cancel()
	<-ctx.Done()
	var dialer net.Dialer
	_, late := dialer.DialContext(ctx, "tcp", closedPort(t))
	// A socket's path is short, so the folder is not under t.TempDir(): on macOS a longer path
	// gives "invalid argument" in place of the missing socket.
	folder, err := testpath.MkdirTemp("ports")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { os.RemoveAll(folder) })
	_, missing := net.Dial("unix", filepath.Join(folder, "rdp.sock"))
	for _, c := range []struct {
		err  error
		want string
	}{
		{refused, ports.ReasonRefused}, {late, ports.ReasonTimeout}, {missing, ports.ReasonRefused},
		{fmt.Errorf("dial: %w", os.ErrPermission), ports.ReasonNotPermitted},
		{errors.New("something else at 192.0.2.7"), ports.ReasonOther},
	} {
		if got := ports.Reason(c.err); got != c.want {
			t.Errorf("the reason of %v is %q, want %q", c.err, got, c.want)
		}
	}
}

func TestTheLastFailureOfEachPortIsKeptInTheOrderOfThePorts(t *testing.T) {
	at := time.Date(2026, 12, 18, 10, 0, 0, 0, time.UTC)
	failures := ports.Failures{Now: func() time.Time { return at }}
	if got := failures.Last(); len(got) != 0 {
		t.Fatalf("a new link has failures %v", got)
	}
	failures.Record(5900, os.ErrDeadlineExceeded)
	failures.Record(22, os.ErrPermission)
	at = at.Add(time.Minute)
	failures.Record(5900, os.ErrNotExist)
	want := []ports.Failure{
		{Port: 22, Reason: ports.ReasonNotPermitted, At: at.Add(-time.Minute)},
		{Port: 5900, Reason: ports.ReasonRefused, At: at},
	}
	if got := failures.Last(); !slices.Equal(got, want) {
		t.Fatalf("the failures are %+v, want %+v", got, want)
	}
}
