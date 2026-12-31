//go:build linux || darwin

package display

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

func starts(t *testing.T, file string) int {
	t.Helper()
	text, err := os.ReadFile(file)
	if err != nil && !os.IsNotExist(err) {
		t.Fatal(err)
	}
	return strings.Count(string(text), "start\n")
}

func TestTRL003AHeldCommandThatEndsByItselfStartsAgainUntilRelease(t *testing.T) {
	file := filepath.Join(t.TempDir(), "starts")
	release, err := hold("sh", "-c", `echo start >> "$0"`, file)
	if err != nil {
		t.Fatal(err)
	}
	deadline := time.Now().Add(10 * time.Second)
	for starts(t, file) < 2 {
		if time.Now().After(deadline) {
			t.Fatal("a held command that ended was not started again in 10 s")
		}
		time.Sleep(50 * time.Millisecond)
	}
	release()
	after := starts(t, file)
	time.Sleep(5 * restartPause)
	if got := starts(t, file); got != after {
		t.Fatalf("the command started %d more times after the release", got-after)
	}
}

func TestTRL003TheReleaseEndsACommandThatWaitsForItsInput(t *testing.T) {
	release, err := hold("cat")
	if err != nil {
		t.Fatal(err)
	}
	ended := make(chan struct{})
	go func() { release(); close(ended) }()
	select {
	case <-ended:
	case <-time.After(5 * time.Second):
		t.Fatal("the release did not end the held command in 5 s")
	}
	if _, err := hold("no-such-program-of-anima"); err == nil {
		t.Fatal("a held command that is not there gave no error")
	}
}
