package dial_test

import (
	"sync/atomic"
	"testing"
	"time"
)

// awakeCount counts the streams that keep the computer awake and those that ended.
type awakeCount struct {
	kept, ended atomic.Int32
	port        atomic.Int32
}

func (a *awakeCount) keep(port uint16) func() {
	a.kept.Add(1)
	a.port.Store(int32(port))
	return func() { a.ended.Add(1) }
}

func waitFor(t *testing.T, what string, done func() bool) {
	t.Helper()
	deadline := time.Now().Add(5 * time.Second)
	for !done() {
		if time.Now().After(deadline) {
			t.Fatalf("%s did not happen in 5 s", what)
		}
		time.Sleep(10 * time.Millisecond)
	}
}

func TestTRL003AStreamThatCarriesBytesKeepsTheComputerAwakeUntilItCloses(t *testing.T) {
	port, _ := echo(t)
	b := newBench(t, func(asked uint16) bool { return int(asked) == port })
	var awake awakeCount
	b.awake = awake.keep

	stream, release, err := b.open(port, 10*time.Second)
	if err != nil {
		t.Fatalf("Open: %v", err)
	}
	exchange(t, stream, "the first message of a display client")
	if awake.kept.Load() != 1 || int(awake.port.Load()) != port || awake.ended.Load() != 0 {
		t.Fatalf("an open stream: kept %d for port %d, ended %d", awake.kept.Load(), awake.port.Load(), awake.ended.Load())
	}
	stream.Close()
	release()
	waitFor(t, "the end of the hold", func() bool { return awake.ended.Load() == 1 })
}

func TestTRL003AStreamThatCarriesNoByteKeepsNothingAwake(t *testing.T) {
	port, connections := echo(t)
	b := newBench(t, func(asked uint16) bool { return int(asked) == port })
	var awake awakeCount
	b.awake = awake.keep

	// A TCP check opens the port and closes it.
	stream, release, err := b.open(port, 10*time.Second)
	if err != nil {
		t.Fatalf("Open: %v", err)
	}
	waitFor(t, "the local connection", func() bool { return connections.Load() == 1 })
	stream.Close()
	release()
	waitFor(t, "the end of the stream", func() bool { return b.delivered.Load() == 1 })
	if awake.kept.Load() != 0 {
		t.Fatal("a stream with no byte kept the computer awake")
	}
}
