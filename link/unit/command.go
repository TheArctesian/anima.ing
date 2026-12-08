package unit

import (
	"context"
	"encoding/json"
	"flag"
	"fmt"
	"io"
	"net/netip"
	"os"
	"os/user"
	"path/filepath"
	"runtime"
)

type shown struct {
	Installed bool   `json:"installed"`
	File      string `json:"file"`
}

func here() (System, error) {
	home, err := os.UserHomeDir()
	if err != nil {
		return System{}, refused("no home folder: set HOME")
	}
	on := System{
		GOOS: runtime.GOOS, UID: os.Getuid(), Home: home,
		ConfigHome: os.Getenv("XDG_CONFIG_HOME"), RuntimeDir: os.Getenv("XDG_RUNTIME_DIR"),
	}
	if runtime.GOOS == "windows" {
		account, err := user.Current()
		if err != nil {
			return System{}, refused("the Windows account cannot be read")
		}
		on.SID = account.Uid
		on.Windows = os.Getenv("SystemRoot")
		on.ConfigHome = os.Getenv("LOCALAPPDATA")
	}
	return on, nil
}

func channelFlag(flags *flag.FlagSet) *string {
	return flags.String("channel", "", "the release channel of the application, like nightly; none for stable")
}

func settingsFrom(args []string) (Settings, Channel, error) {
	flags := flag.NewFlagSet("unit install", flag.ContinueOnError)
	flags.SetOutput(io.Discard)
	state := flags.String("state", "", "the state directory")
	listen := flags.String("listen", "", "the local loopback address, 127.0.0.1:PORT")
	socket := flags.String("daemon-socket", "", "the path of a Unix socket for the metrics daemon")
	channel := channelFlag(flags)
	if err := flags.Parse(args); err != nil || flags.NArg() != 0 || *state == "" {
		return Settings{}, "", refused("use: unit install -state DIR -listen 127.0.0.1:PORT [-daemon-socket SOCKET-PATH] [-channel NAME]")
	}
	address, err := netip.ParseAddrPort(*listen)
	if err != nil || address.Addr() != netip.AddrFrom4([4]byte{127, 0, 0, 1}) {
		return Settings{}, "", refused("-listen must be 127.0.0.1:PORT")
	}
	program, err := os.Executable()
	if err == nil {
		program, err = filepath.EvalSymlinks(program)
	}
	if err != nil {
		return Settings{}, "", refused("the path of this program cannot be read")
	}
	return Settings{Program: program, State: *state, Port: address.Port(), DaemonSocket: *socket}, Channel(*channel), nil
}

func install(ctx context.Context, args []string, run Runner) error {
	settings, channel, err := settingsFrom(args)
	if err != nil {
		return err
	}
	on, err := here()
	if err != nil {
		return err
	}
	on.Channel = channel
	plan, err := PlanFor(settings, on)
	if err != nil {
		return err
	}
	if err := CheckProgram(settings.Program, on.UID); err != nil {
		return err
	}
	return Install(ctx, plan, run)
}

// placeFrom is the place of the unit that "unit remove" or "unit show" names with its arguments.
func placeFrom(command string, args []string) (Plan, error) {
	flags := flag.NewFlagSet("unit "+command, flag.ContinueOnError)
	flags.SetOutput(io.Discard)
	channel := channelFlag(flags)
	if err := flags.Parse(args); err != nil || flags.NArg() != 0 {
		return Plan{}, refused("use: unit remove [-channel NAME], or unit show [-channel NAME]")
	}
	on, err := here()
	if err != nil {
		return Plan{}, err
	}
	on.Channel = Channel(*channel)
	return Place(on)
}

// Command does "anima-link unit install|remove|show" for this user; show writes one JSON line to out.
func Command(ctx context.Context, args []string, out io.Writer) error {
	if len(args) == 0 {
		return refused("use: unit install|remove|show")
	}
	switch args[0] {
	case "install":
		return install(ctx, args[1:], Run)
	case "remove":
		plan, err := placeFrom(args[0], args[1:])
		if err != nil {
			return err
		}
		return Remove(ctx, plan, Run)
	case "show":
		plan, err := placeFrom(args[0], args[1:])
		if err != nil {
			return err
		}
		answer, err := json.Marshal(shown{Installed: Installed(plan), File: plan.File})
		if err != nil {
			return err
		}
		_, err = fmt.Fprintln(out, string(answer))
		return err
	default:
		return refused("use: unit install|remove|show")
	}
}
