package display

import (
	"errors"

	"golang.org/x/sys/windows"
)

// errNotSet means that Windows did not take the execution state.
var errNotSet = errors.New("display: Windows did not set the execution state of the thread")

var setThreadExecutionState = windows.NewLazySystemDLL("kernel32.dll").NewProc("SetThreadExecutionState")

// windowsOS keeps the computer and the display awake from the link itself: on Windows the link runs in the session
// of the person, as the task that "anima-link unit install" makes (a logon trigger and an interactive token).
type windowsOS struct{}

// System gives the execution state of Windows.
func System() Commands { return windowsOS{} }

// Wake resets the idle timer of the display once, from any thread.
func (windowsOS) Wake() error { return executionState(esDisplayRequired) }

// Hold keeps the system and the display required on one locked thread until release.
func (windowsOS) Hold() (func(), error) { return holdOnThread(executionState) }

func executionState(flags uint32) error {
	if err := setThreadExecutionState.Find(); err != nil {
		return err
	}
	if previous, _, _ := setThreadExecutionState.Call(uintptr(flags)); previous == 0 {
		return errNotSet
	}
	return nil
}
