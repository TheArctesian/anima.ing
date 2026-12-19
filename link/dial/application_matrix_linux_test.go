//go:build linux

package dial_test

// Task H172 (disposable, review only): the rows of the compatibility and refusal matrix of
// docs/research/hosting/h172-link-channel.md that the existing Link request path can show with the
// synthetic protected end of application_channel_linux_test.go. The protected end is a model with
// the assumptions of that file; only Desk, ParseRequest, Local.Give and Deliver are production
// code here. Delete this file with that one when the tests of the real mode land.

import (
	"context"
	"errors"
	"os"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/dial"
)

func TestH172TheHubGetsOnlyTheBytesThatFollowTheProofOfTheRecordedLaunch(t *testing.T) {
	port, substitute := echo(t)
	record := newRecord("deployment-1", "launch-1", uint16(port))
	end := startEnd(t, record.proof, nil)
	b := channelBench(t, record, end)

	stream := openStream(t, b, port)
	readGreeting(t, stream)
	exchange(t, stream, "from the hub")
	if substitute.Load() != 0 {
		t.Fatal("the link reached the program on the TCP port of the application")
	}
}

func TestH172EachFalseProofIsRefusedBeforeAnyApplicationByte(t *testing.T) {
	old := newRecord("deployment-1", "launch-1", 0)
	for _, c := range []struct {
		name   string
		proves func(record launchRecord) func([]byte) string
		change func(t *testing.T, record *launchRecord, end *protectedEnd)
	}{
		{name: "a wrong key", proves: func(record launchRecord) func([]byte) string {
			record.key = old.key
			return record.proof
		}},
		{name: "a replayed proof", proves: func(record launchRecord) func([]byte) string {
			recorded := record.proof([]byte("an earlier challenge"))
			return func([]byte) string { return recorded }
		}},
		{name: "a restored record of an earlier launch", change: func(_ *testing.T, record *launchRecord, _ *protectedEnd) {
			old.port = record.port
			*record = old
		}},
		{name: "a launch that the owner recorded for a different hub", proves: func(record launchRecord) func([]byte) string {
			record.hub = anotherHub
			return record.proof
		}},
		{name: "a reserved folder that others can list", change: func(t *testing.T, _ *launchRecord, end *protectedEnd) {
			if err := os.Chmod(end.reserved, 0o115); err != nil {
				t.Fatal(err)
			}
		}},
		{name: "a stopped launch", change: func(_ *testing.T, _ *launchRecord, end *protectedEnd) { end.stop() }},
	} {
		t.Run(c.name, func(t *testing.T) {
			port, substitute := echo(t)
			record := newRecord("deployment-1", "launch-2", uint16(port))
			prove := record.proof
			if c.proves != nil {
				prove = c.proves(record)
			}
			end := startEnd(t, prove, nil)
			if c.change != nil {
				c.change(t, &record, end)
			}
			if _, _, err := channelBench(t, record, end).open(port, 5*time.Second); !errors.Is(err, dial.ErrClosed) {
				t.Fatalf("Open: %v, want ErrClosed", err)
			}
			if substitute.Load() != 0 {
				t.Fatal("the link fell back to the TCP port of the application")
			}
		})
	}
}

func TestH172AnUncertainStartupIsRefusedBeforeTheHubStopsWaiting(t *testing.T) {
	port, substitute := echo(t)
	record := newRecord("deployment-1", "launch-1", uint16(port))
	end := startEnd(t, func([]byte) string { return "" }, nil)
	b := channelBench(t, record, end)

	started := time.Now()
	if _, _, err := b.open(port, dial.AnswerLimit); !errors.Is(err, dial.ErrClosed) {
		t.Fatalf("Open: %v, want ErrClosed", err)
	}
	if waited := time.Since(started); waited >= dial.AnswerLimit-time.Second {
		t.Fatalf("the refusal came after %v, at the limit of the hub", waited)
	}
	endedWithin(t, end, 5*time.Second)
	if substitute.Load() != 0 {
		t.Fatal("the link fell back to the TCP port of the application")
	}
}

func TestH172AWithdrawalBeforeEachChangeEndsTheStreamAndNeedsAFreshAdmission(t *testing.T) {
	for _, change := range []struct {
		name       string
		deployment string
		runs       bool
	}{
		{"stop", "", false}, {"apply", "deployment-2", true}, {"back", "deployment-0", true},
		{"restore", "deployment-1", true}, {"settings change", "deployment-1", true},
	} {
		t.Run(change.name, func(t *testing.T) {
			port, substitute := echo(t)
			record := newRecord("deployment-1", "launch-1", uint16(port))
			end := startEnd(t, record.proof, nil)
			grant, withdraw := context.WithCancel(context.Background())
			b := channelBench(t, record, end)
			b.permit = permitOnly(grant, record.port)
			stream := openStream(t, b, port)
			readGreeting(t, stream)

			withdraw()
			streamEndsWithin(t, stream, 5*time.Second)
			endedWithin(t, end, 5*time.Second)
			if _, _, err := b.open(port, 5*time.Second); !errors.Is(err, dial.ErrRefused) {
				t.Fatalf("Open while withdrawn: %v, want ErrRefused", err)
			}
			end.stop()
			b.permit = permitOnly(context.Background(), record.port)
			if change.runs {
				admitOnlyTheNextLaunch(t, b, record, change.deployment)
			} else if _, _, err := b.open(port, 5*time.Second); !errors.Is(err, dial.ErrClosed) {
				t.Fatalf("Open after stop: %v, want ErrClosed", err)
			}
			if substitute.Load() != 0 {
				t.Fatal("the link fell back to the TCP port of the application")
			}
		})
	}
}

// admitOnlyTheNextLaunch starts the launch after the change: the record of the earlier launch
// does not admit it, and only a fresh admission of the new launch reaches the application.
func admitOnlyTheNextLaunch(t *testing.T, b *bench, earlier launchRecord, deployment string) {
	t.Helper()
	next := newRecord(deployment, "launch-2", earlier.port)
	end := startEnd(t, next.proof, nil)
	b.service = check(earlier, end.path)
	if _, _, err := b.open(int(earlier.port), 5*time.Second); !errors.Is(err, dial.ErrClosed) {
		t.Fatalf("the admission of the earlier launch: %v, want ErrClosed", err)
	}
	b.service = check(next, end.path)
	readGreeting(t, openStream(t, b, int(earlier.port)))
}

func TestH172AGrantWithdrawnWhileTheLinkReachesTheHubRefusesTheProvenStream(t *testing.T) {
	port, substitute := echo(t)
	record := newRecord("deployment-1", "launch-1", uint16(port))
	end := startEnd(t, record.proof, nil)
	grant, withdraw := context.WithCancel(context.Background())
	b := channelBench(t, record, end)
	b.permit = permitOnly(grant, record.port)
	b.beforeHub = withdraw

	if _, _, err := b.open(port, 5*time.Second); !errors.Is(err, dial.ErrRefused) {
		t.Fatalf("Open: %v, want ErrRefused", err)
	}
	endedWithin(t, end, 5*time.Second)
	if substitute.Load() != 0 {
		t.Fatal("the link fell back to the TCP port of the application")
	}
}

func TestH172AProvenStreamThatComesAfterTheHubGaveUpIsDiscarded(t *testing.T) {
	port, substitute := echo(t)
	record := newRecord("deployment-1", "launch-1", uint16(port))
	hold := make(chan struct{})
	end := startEnd(t, record.proof, hold)
	b := channelBench(t, record, end)

	if _, _, err := b.open(port, 300*time.Millisecond); !errors.Is(err, dial.ErrTimeout) {
		t.Fatalf("Open: %v, want ErrTimeout", err)
	}
	close(hold)
	endedWithin(t, end, 5*time.Second)
	deadline := time.Now().Add(5 * time.Second)
	for b.delivered.Load() != 1 {
		if time.Now().After(deadline) {
			t.Fatal("the desk did not drop the late stream within 5 s")
		}
		time.Sleep(10 * time.Millisecond)
	}
	if substitute.Load() != 0 {
		t.Fatal("the link fell back to the TCP port of the application")
	}
}

func TestH172TheLossOfTheSupervisorEndsTheStreamWithNoFallback(t *testing.T) {
	port, substitute := echo(t)
	record := newRecord("deployment-1", "launch-1", uint16(port))
	end := startEnd(t, record.proof, nil)
	b := channelBench(t, record, end)
	stream := openStream(t, b, port)
	readGreeting(t, stream)

	end.stop()
	streamEndsWithin(t, stream, 5*time.Second)
	if _, _, err := b.open(port, 5*time.Second); !errors.Is(err, dial.ErrClosed) {
		t.Fatalf("Open after the loss: %v, want ErrClosed", err)
	}
	if substitute.Load() != 0 {
		t.Fatal("the link fell back to the TCP port of the application")
	}
}
