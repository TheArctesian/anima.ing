package display

import (
	"errors"
	"slices"
	"sync"
	"testing"
)

// states records the flags that holdOnThread gives, as SetThreadExecutionState would get them.
type states struct {
	mu    sync.Mutex
	flags []uint32
	err   error
}

func (s *states) set(flags uint32) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.flags = append(s.flags, flags)
	return s.err
}

func (s *states) given() []uint32 {
	s.mu.Lock()
	defer s.mu.Unlock()
	return slices.Clone(s.flags)
}

func TestTRL040AHoldKeepsTheSystemAndTheDisplayRequiredUntilItsReleaseClearsIt(t *testing.T) {
	recorded := &states{}
	release, err := holdOnThread(recorded.set)
	if err != nil {
		t.Fatal(err)
	}
	if got := recorded.given(); !slices.Equal(got, []uint32{esContinuous | esSystemRequired | esDisplayRequired}) {
		t.Fatalf("while held the flags are %#x, want ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED", got)
	}
	release()
	release()
	if got := recorded.given(); !slices.Equal(got[1:], []uint32{esContinuous}) {
		t.Errorf("after the release the flags are %#x, want ES_CONTINUOUS alone, once", got)
	}
}

func TestTRL040AHoldThatWindowsRefusesIsAnErrorAndHoldsNothing(t *testing.T) {
	refusal := errors.New("refused")
	recorded := &states{err: refusal}
	release, err := holdOnThread(recorded.set)
	if !errors.Is(err, refusal) || release != nil {
		t.Fatalf("hold = %v, %v; want the error of Windows and no release", release != nil, err)
	}
	if got := recorded.given(); len(got) != 1 {
		t.Errorf("the flags given are %#x, want only the refused hold", got)
	}
}
