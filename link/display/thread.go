package display

import (
	"runtime"
	"sync"
)

// The flags of the execution state of a Windows thread (SetThreadExecutionState).
const (
	esSystemRequired  = 0x00000001
	esDisplayRequired = 0x00000002
	esContinuous      = 0x80000000
)

// holdOnThread keeps an execution state that belongs to one OS thread (TRL-040). A goroutine locked to its thread
// gives set the flags of the hold, waits for release, and then gives set the flag that clears the state on the
// same thread. The goroutine ends locked to its thread, so Go ends the thread, and with it a state that the clear
// left. An error of the first set is the error of the hold.
func holdOnThread(set func(flags uint32) error) (release func(), err error) {
	held := make(chan error, 1)
	stop, done := make(chan struct{}), make(chan struct{})
	go func() {
		defer close(done)
		runtime.LockOSThread()
		if err := set(esContinuous | esSystemRequired | esDisplayRequired); err != nil {
			held <- err
			return
		}
		held <- nil
		<-stop
		_ = set(esContinuous)
	}()
	if err := <-held; err != nil {
		<-done
		return nil, err
	}
	return sync.OnceFunc(func() {
		close(stop)
		<-done
	}), nil
}
