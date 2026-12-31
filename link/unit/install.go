package unit

import (
	"context"
	"errors"
	"fmt"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"time"
)

const stepDeadline = 30 * time.Second

// Runner runs one step and returns the exit status of its program; the error means the step could not run.
type Runner func(ctx context.Context, step Step) (status int, err error)

// Run is the Runner of the real system. It keeps no output of the program, as the output can name paths (LOG-007).
func Run(ctx context.Context, step Step) (int, error) {
	ctx, cancel := context.WithTimeout(ctx, stepDeadline)
	defer cancel()
	command := exec.CommandContext(ctx, step.Program, step.Args...)
	env, directory := commandEnvironment()
	command.Env = append(env, step.Env...)
	command.Dir = directory
	err := command.Run()
	var exit *exec.ExitError
	if errors.As(err, &exit) && exit.Exited() && ctx.Err() == nil {
		return exit.ExitCode(), nil
	}
	return 0, err
}

// stepName is the file name of the program and its first argument that is not an option, like "launchctl bootstrap".
// The other arguments can name paths, so they stay out of an error.
func stepName(step Step) string {
	name := step.Program[strings.LastIndexAny(step.Program, `/\`)+1:]
	for _, arg := range step.Args {
		if !strings.HasPrefix(arg, "-") {
			return name + " " + arg
		}
	}
	return name
}

func runAll(ctx context.Context, run Runner, steps []Step) error {
	for _, step := range steps {
		status, err := run(ctx, step)
		if status != 0 && err == nil && step.RetryAfter > 0 {
			select {
			case <-ctx.Done():
				return ctx.Err()
			case <-time.After(step.RetryAfter):
			}
			status, err = run(ctx, step)
		}
		if step.MayFail || (status == 0 && err == nil) {
			continue
		}
		if err != nil {
			return fmt.Errorf("unit: %s: %w", stepName(step), err)
		}
		return fmt.Errorf("unit: %s failed with exit status %d", stepName(step), status)
	}
	return nil
}

// Install writes the unit's file and starts it, restarting a running unit so it uses the new file.
func Install(ctx context.Context, plan Plan, run Runner) error {
	if err := prepareDirectory(filepath.Dir(plan.File)); err != nil {
		return err
	}
	// The rename keeps a reader from finding half a file.
	next := plan.File + ".next"
	if err := os.WriteFile(next, unitBytes(plan.Content), 0o644); err != nil {
		return err
	}
	if err := os.Rename(next, plan.File); err != nil {
		_ = os.Remove(next)
		return err
	}
	return runAll(ctx, run, plan.Start)
}

// Remove stops the unit and deletes its file; an absent unit is not an error.
func Remove(ctx context.Context, plan Plan, run Runner) error {
	if err := runAll(ctx, run, plan.Stop); err != nil {
		return err
	}
	if err := os.Remove(plan.File); err != nil && !errors.Is(err, fs.ErrNotExist) {
		return err
	}
	return runAll(ctx, run, plan.After)
}

// Installed reports whether the file of the unit is there.
func Installed(plan Plan) bool {
	_, err := os.Lstat(plan.File)
	return err == nil
}
