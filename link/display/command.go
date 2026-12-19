//go:build linux || darwin

package display

import (
	"errors"
	"io"
	"os/exec"
	"sync"
	"time"
)

// restartPause is the first wait before a held command that ended by itself starts again. The wait doubles, to at
// most longestPause, while the command ends soon after each start, so a command that fails at once does not run
// each second.
const (
	restartPause = time.Second
	longestPause = time.Minute
)

// run starts a command and waits for it.
func run(name string, args ...string) error {
	path, err := exec.LookPath(name)
	if err != nil {
		return err
	}
	return exec.Command(path, args...).Run()
}

// hold keeps a command running until release: a command that ends by itself (its time limit) starts again.
// Each command gets a pipe as its standard input, which closes when the link stops for any reason, so a command
// that waits for its input ends with the link.
func hold(name string, args ...string) (release func(), err error) {
	path, err := exec.LookPath(name)
	if err != nil {
		return nil, err
	}
	running, err := start(path, args)
	if err != nil {
		return nil, err
	}
	stop, done := make(chan struct{}), make(chan struct{})
	go func() {
		defer close(done)
		pause := restartPause
		for running != nil {
			select {
			case <-stop:
				running.end()
				return
			case <-running.ended:
			}
			if time.Since(running.started) >= longestPause {
				pause = restartPause
			}
			select {
			case <-stop:
				return
			case <-time.After(pause):
			}
			pause = min(2*pause, longestPause)
			running, _ = start(path, args)
		}
	}()
	return sync.OnceFunc(func() {
		close(stop)
		<-done
	}), nil
}

type child struct {
	command *exec.Cmd
	input   io.Closer
	started time.Time
	ended   chan struct{}
}

func start(path string, args []string) (*child, error) {
	command := exec.Command(path, args...)
	input, err := command.StdinPipe()
	if err != nil {
		return nil, err
	}
	if err := command.Start(); err != nil {
		return nil, errors.Join(err, input.Close())
	}
	held := &child{command: command, input: input, started: time.Now(), ended: make(chan struct{})}
	go func() {
		_ = command.Wait()
		close(held.ended)
	}()
	return held, nil
}

func (c *child) end() {
	_ = c.input.Close()
	_ = c.command.Process.Kill()
	<-c.ended
}
