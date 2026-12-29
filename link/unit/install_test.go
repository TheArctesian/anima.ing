//go:build unix

package unit

import (
	"bytes"
	"context"
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// recorded runs no program; each answer is an exit status, and no answer is a success.
type recorded struct {
	ran     []string
	answers []int
}

func (r *recorded) run(_ context.Context, step Step) (int, error) {
	r.ran = append(r.ran, strings.Join(step.Args, " "))
	if len(r.answers) == 0 {
		return 0, nil
	}
	answer := r.answers[0]
	r.answers = r.answers[1:]
	return answer, nil
}

func planIn(t *testing.T) Plan {
	t.Helper()
	plan, err := PlanFor(settings, System{GOOS: "darwin", UID: 501, Home: t.TempDir()})
	if err != nil {
		t.Fatal(err)
	}
	plan.Start[1].RetryAfter = 1
	return plan
}

func TestHMD058InstallWritesTheFileThenStartsTheUnitAndRemoveTakesBothAway(t *testing.T) {
	plan := planIn(t)
	runner := &recorded{}
	if err := Install(context.Background(), plan, runner.run); err != nil {
		t.Fatal(err)
	}
	written, err := os.ReadFile(plan.File)
	if err != nil || string(written) != plan.Content {
		t.Fatalf("the file of the unit: %v", err)
	}
	if len(runner.ran) != 2 || !strings.HasPrefix(runner.ran[1], "bootstrap ") || !Installed(plan) {
		t.Fatalf("ran %v, installed %v", runner.ran, Installed(plan))
	}

	runner = &recorded{}
	if err := Remove(context.Background(), plan, runner.run); err != nil {
		t.Fatal(err)
	}
	if Installed(plan) || len(runner.ran) != 1 || !strings.HasPrefix(runner.ran[0], "bootout ") {
		t.Fatalf("after remove: installed %v, ran %v", Installed(plan), runner.ran)
	}
	if err := Remove(context.Background(), plan, (&recorded{}).run); err != nil {
		t.Errorf("a second remove: %v, want no error", err)
	}
}

func TestAUnitThatIsNotLoadedMayFailToStopAndTheStartIsTriedOnceMore(t *testing.T) {
	plan := planIn(t)
	// The bootout fails (nothing is loaded), the first bootstrap fails, the second passes.
	runner := &recorded{answers: []int{3, 5, 0}}
	if err := Install(context.Background(), plan, runner.run); err != nil {
		t.Fatalf("install: %v", err)
	}
	if len(runner.ran) != 3 {
		t.Errorf("ran %v, want the bootstrap twice", runner.ran)
	}

	runner = &recorded{answers: []int{0, 5, 5}}
	err := Install(context.Background(), plan, runner.run)
	if err == nil || err.Error() != "unit: launchctl bootstrap failed with exit status 5" {
		t.Errorf("a start that fails twice: err = %v, want a failure that names the command and its status", err)
	}
}

func TestTRL026AStepThatExitsWithAStatusNamesTheProgramAndTheStatusAndNoPathOrOutput(t *testing.T) {
	folder := t.TempDir()
	program := filepath.Join(folder, "launchctl")
	script := "#!/bin/sh\necho \"/Users/someone/private\" >&2\nexit 5\n"
	if err := os.WriteFile(program, []byte(script), 0o755); err != nil {
		t.Fatal(err)
	}
	plan := Plan{
		File:  filepath.Join(folder, "LaunchAgents", "ing.anima.link.plist"),
		Start: []Step{{Program: program, Args: []string{"bootstrap", "gui/501", "/Users/someone/unit.plist"}}},
	}
	err := Install(context.Background(), plan, Run)
	if err == nil || err.Error() != "unit: launchctl bootstrap failed with exit status 5" {
		t.Fatalf("install = %v, want the program, its first argument and its exit status only", err)
	}

	plan.Stop = []Step{{Program: filepath.Join(folder, "absent"), Args: []string{"bootout"}}}
	if err := Remove(context.Background(), plan, Run); err == nil || !strings.HasPrefix(err.Error(), "unit: absent bootout: ") {
		t.Errorf("remove with a program that cannot run = %v, want the step and the cause", err)
	}
}

func TestTRL026AFailedStepIsNamedByItsProgramAndItsFirstArgumentThatIsNotAnOption(t *testing.T) {
	linux, err := PlanFor(settings, System{GOOS: "linux", UID: 1000, Home: "/home/me"})
	if err != nil {
		t.Fatal(err)
	}
	windows, err := Place(System{GOOS: "windows", SID: "S-1-5-21-1-2-3-1001", Windows: `C:\Windows`, ConfigHome: `C:\Users\me\AppData\Local`})
	if err != nil {
		t.Fatal(err)
	}
	for want, steps := range map[string][]Step{
		"unit: systemctl daemon-reload failed with exit status 1": linux.Start,
		"unit: schtasks.exe /Create failed with exit status 1":    windows.Start,
	} {
		if err := runAll(context.Background(), (&recorded{answers: []int{1, 1}}).run, steps); err == nil || err.Error() != want {
			t.Errorf("err = %v, want %q", err, want)
		}
	}
}

func TestHMD058AProgramThatOtherUsersCanReplaceIsRefused(t *testing.T) {
	folder := t.TempDir()
	program := filepath.Join(folder, "anima-link")
	if err := os.WriteFile(program, []byte("#!/bin/sh\n"), 0o755); err != nil {
		t.Fatal(err)
	}
	uid := os.Getuid()
	if err := CheckProgram(program, uid); err != nil {
		t.Fatalf("a program of this user in a folder of this user: %v", err)
	}
	refusedAfter := func(what string, path string, mode os.FileMode) {
		t.Helper()
		if err := os.Chmod(path, mode); err != nil {
			t.Fatal(err)
		}
		if err := CheckProgram(program, uid); !errors.Is(err, ErrRefused) {
			t.Errorf("%s: err = %v, want ErrRefused", what, err)
		}
	}
	refusedAfter("a program that its group can write", program, 0o775)
	refusedAfter("a program that its owner cannot run", program, 0o644)
	if err := os.Chmod(program, 0o755); err != nil {
		t.Fatal(err)
	}
	refusedAfter("a folder that others can write", folder, 0o777)
	if err := os.Chmod(folder, 0o755); err != nil {
		t.Fatal(err)
	}
	if err := CheckProgram(program, uid+1); !errors.Is(err, ErrRefused) {
		t.Errorf("a program of a different user: err = %v, want ErrRefused", err)
	}
	if err := CheckProgram(filepath.Join(folder, "absent"), uid); !errors.Is(err, ErrRefused) {
		t.Errorf("an absent program: err = %v, want ErrRefused", err)
	}
}

func TestTheCommandShowsWhetherTheUnitIsInstalledAndRefusesAWrongUse(t *testing.T) {
	home := t.TempDir()
	t.Setenv("HOME", home)
	t.Setenv("XDG_CONFIG_HOME", "")
	t.Setenv("XDG_RUNTIME_DIR", "")
	var out bytes.Buffer
	if err := Command(context.Background(), []string{"show"}, &out); err != nil {
		t.Fatal(err)
	}
	if !strings.HasPrefix(out.String(), `{"installed":false,"file":"`+home) {
		t.Errorf("show = %q", out.String())
	}
	stable := out.String()
	out.Reset()
	if err := Command(context.Background(), []string{"show", "-channel", "nightly"}, &out); err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(out.String(), "nightly") || out.String() == stable {
		t.Errorf("show -channel nightly = %q, the same unit as stable %q", out.String(), stable)
	}
	for _, args := range [][]string{
		nil, {"sideways"}, {"show", "more"}, {"remove", "more"}, {"show", "-channel", "Nightly"},
		{"install", "-state", "/s", "-listen", "127.0.0.1:41001", "-channel", "../x"},
		{"install"}, {"install", "-state", "/s"}, {"install", "-state", "/s", "-listen", "0.0.0.0:41001"},
		{"install", "-state", "/s", "-listen", "127.0.0.1:0"}, {"install", "-state", "relative", "-listen", "127.0.0.1:41001"},
	} {
		if err := Command(context.Background(), args, &out); !errors.Is(err, ErrRefused) {
			t.Errorf("unit %v: err = %v, want ErrRefused", args, err)
		}
	}
}
