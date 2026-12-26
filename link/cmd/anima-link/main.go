// Command anima-link carries the hub's traffic over an encrypted link (docs/plans/one-click/one-click-plan.md, Section 4.1).
package main

import (
	"bufio"
	"context"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"io"
	"os"
	"os/signal"
	"strings"
	"syscall"

	"github.com/TheArctesian/anima/link/directsession"
	"github.com/TheArctesian/anima/link/exit"
	"github.com/TheArctesian/anima/link/identity"
	"github.com/TheArctesian/anima/link/localuser"
	"github.com/TheArctesian/anima/link/statedir"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/unit"
	"github.com/TheArctesian/anima/link/vultr"
)

const usage = `usage: anima-link hub -state DIR -target SOCKET-PATH|127.0.0.1:PORT [-relay HOST[:PORT][,HOST[:PORT]...] [-replace-relay]] [-relay-keys URL -relay-keys-token-file PATH] [-stop-with-stdin]
       anima-link device -state DIR [-listen 127.0.0.1:PORT] [-daemon-socket SOCKET-PATH] [-no-display-wake] [-no-wake-on-lan] [-stop-with-stdin]
       anima-link join -state DIR [-hub-name NAME]   (the invite is read from standard input)
       anima-link hub-address -state DIR   (an address of the hub that the account holds is read from standard input)
       anima-link ports -state DIR [on|off PORT]   (the local ports that the hub may reach: 22, 5900)
       anima-link vultr -state DIR   (JSON request on stdin)
       anima-link exit [-relay HOST] offer   (caller public key on stdin)
       anima-link exit -state DIR [-listen 127.0.0.1:PORT] connect   (exit code on stdin)
       anima-link session -state DIR   (prints a key of one use; the address of a direct session is read from standard input)
       anima-link ctl -state DIR VERB [JSON-ARGUMENTS]
       anima-link unit install -state DIR -listen 127.0.0.1:PORT [-daemon-socket SOCKET-PATH] [-channel NAME]   (the device link as a unit of this user)
       anima-link unit remove|show [-channel NAME]`

type stdio struct {
	in  io.Reader
	out io.Writer
	err io.Writer
}

func main() {
	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGINT, syscall.SIGTERM)
	defer stop()
	os.Exit(run(ctx, os.Args[1:], stdio{os.Stdin, os.Stdout, os.Stderr}))
}

// run returns the exit code: 0 done, 1 failed, 2 wrong use.
func run(ctx context.Context, args []string, streams stdio) int {
	commands := map[string]func(context.Context, []string, stdio) error{
		"vultr":       runVultr,
		"exit":        runExit,
		"session":     runSession,
		"hub":         runHub,
		"device":      runDevice,
		"join":        runJoin,
		"ports":       runPorts,
		"ctl":         runCtl,
		"hub-address": runHubAddress,
		"unit": func(ctx context.Context, args []string, streams stdio) error {
			return unit.Command(ctx, args, streams.out)
		},
	}
	if len(args) == 0 || commands[args[0]] == nil {
		fmt.Fprintln(streams.err, usage)
		return 2
	}
	err := commands[args[0]](ctx, args[1:], streams)
	switch {
	case err == nil:
		return 0
	case errors.Is(err, errUsage), errors.Is(err, flag.ErrHelp):
		fmt.Fprintln(streams.err, usage)
		return 2
	default:
		fmt.Fprintln(streams.err, "anima-link:", err)
		return 1
	}
}

var errUsage = errors.New("wrong use")

func stateFlags(name string) (*flag.FlagSet, *string) {
	flags := flag.NewFlagSet(name, flag.ContinueOnError)
	flags.SetOutput(io.Discard)
	return flags, flags.String("state", "", "the state directory")
}

// stopWhenClosed ends the command when the application that holds the other end of the stdin pipe stops.
func stopWhenClosed(stream io.Reader, stop context.CancelFunc) {
	_, _ = io.Copy(io.Discard, stream)
	stop()
}

func runExit(ctx context.Context, args []string, streams stdio) error {
	flags, path := stateFlags("exit")
	stop := flags.Bool("stop-with-stdin", false, "end with the desktop app")
	stats := flags.Bool("stats", false, "report tunnel traffic on stdout")
	lookup := flags.Bool("public-ip", false, "include ipify exit address with stats")
	listen := flags.String("listen", "127.0.0.1:1080", "loopback SOCKS address")
	relay := flags.String("relay", "", "operator relay")
	if flags.Parse(args) != nil || flags.NArg() != 1 {
		return errUsage
	}
	reader := bufio.NewReaderSize(streams.in, 16384)
	line, err := reader.ReadSlice('\n')
	if err != nil {
		return errUsage
	}
	value := strings.TrimSpace(string(line))
	ctx, cancel := context.WithCancel(ctx)
	defer cancel()
	if *stop {
		go stopWhenClosed(reader, cancel)
	}
	switch flags.Arg(0) {
	case "offer":
		return exit.Offer(ctx, value, *relay, streams.out)
	case "connect":
		return exit.Connect(ctx, exit.Client{State: *path, Listen: *listen, Code: value, Stats: *stats, Lookup: *lookup}, streams.out)
	default:
		return errUsage
	}
}

// runSession shows one session of another device (K4 Section 15.1). The address is a secret, so it is no argument.
func runSession(ctx context.Context, args []string, streams stdio) error {
	flags, path := stateFlags("session")
	if flags.Parse(args) != nil || *path == "" || flags.NArg() != 0 {
		return errUsage
	}
	dir, err := statedir.Beside(*path)
	if err != nil {
		return err
	}
	defer dir.Close()
	joined, err := identity.SavedDevice(dir)
	if err != nil {
		return err
	}
	ctx, stop := context.WithCancel(ctx)
	defer stop()
	reader := bufio.NewReaderSize(streams.in, 16384)
	viewer := directsession.Viewer{Key: tunnel.NewPrivateKey(), Relay: joined.Hub.Relay(), SameUser: localuser.Check}
	address, err := viewer.Address(reader, streams.out)
	if err != nil {
		return err
	}
	go stopWhenClosed(reader, stop)
	return viewer.Connect(ctx, address, streams.out)
}

func runVultr(ctx context.Context, args []string, streams stdio) error {
	flags, path := stateFlags("vultr")
	if flags.Parse(args) != nil || flags.NArg() != 0 {
		return errUsage
	}
	var request vultr.Request
	if json.NewDecoder(io.LimitReader(streams.in, 16384)).Decode(&request) != nil {
		return errUsage
	}
	result, err := request.Run(ctx, *path)
	if err != nil {
		return err
	}
	return json.NewEncoder(streams.out).Encode(result)
}
