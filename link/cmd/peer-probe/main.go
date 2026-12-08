// Command peer-probe is the tool of the spike L1-12 (docs/plans/compute-plan.md): a model request from one
// device to a port of a different device through the link, with the node as a Tailcat server of its own.
// It adds no function to Anima; the record is docs/research/compute/peer-path-spike.md.
package main

import (
	"bufio"
	"context"
	"errors"
	"flag"
	"fmt"
	"io"
	"os"
	"os/signal"
	"strings"
	"syscall"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
)

const usage = `usage: peer-probe local [-relay HOST[:PORT]] [-runs N]
       peer-probe node -admit CALLER-KEY [-relay HOST[:PORT]]   (prints the address of the node)
       peer-probe caller [-runs N]   (prints its key, then reads the address of the node from standard input)
Set TS_DEBUG_ALWAYS_USE_DERP=true to send each packet through the relay`

// modelPort is the port of the node that carries model requests; the node joins it to its loopback model.
const modelPort uint16 = 80

func main() {
	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGINT, syscall.SIGTERM)
	defer stop()
	if err := run(ctx, os.Args[1:], os.Stdin, os.Stdout); err != nil {
		fmt.Fprintln(os.Stderr, "peer-probe:", err)
		os.Exit(1)
	}
}

func run(ctx context.Context, args []string, in io.Reader, out io.Writer) error {
	if len(args) == 0 {
		return errors.New(usage)
	}
	flags := flag.NewFlagSet(args[0], flag.ContinueOnError)
	relayHost := flags.String("relay", "", "a relay of your own (LNK-007); empty takes the nearest shared relay")
	admit := flags.String("admit", "", "node: the key of the one caller that the node admits")
	runs := flags.Int("runs", 20, "the requests of each measured series")
	if err := flags.Parse(args[1:]); err != nil {
		return err
	}
	relay, err := relayOf(*relayHost)
	if err != nil {
		return err
	}
	switch args[0] {
	case "local":
		return runLocal(ctx, relay, *runs, out)
	case "node":
		return runNode(ctx, relay, *admit, out)
	case "caller":
		return runCaller(ctx, *runs, in, out)
	default:
		return errors.New(usage)
	}
}

func relayOf(host string) (tunnel.Relay, error) {
	if host == "" {
		return tunnel.Relay{}, nil
	}
	return tunnel.OwnRelay(host)
}

// runLocal runs the node and the caller in one process, then the failure cases.
func runLocal(ctx context.Context, relay tunnel.Relay, runs int, out io.Writer) error {
	callerKey := tunnel.NewPrivateKey()
	node, err := startNode(ctx, relay, func(k tunnel.DeviceKey) bool { return k == callerKey.Public() })
	if err != nil {
		return err
	}
	defer node.Close()
	fmt.Fprintf(out, "node: relay %s\n", node.hub.Relay().Name())
	c, err := newCaller(callerKey, node.hub.Address(), 60*time.Second)
	if err != nil {
		return err
	}
	err = measure(ctx, c, runs, out)
	_ = c.Close()
	if err != nil {
		return err
	}
	return failures(ctx, node, callerKey, out)
}

func runNode(ctx context.Context, relay tunnel.Relay, admitted string, out io.Writer) error {
	var caller tunnel.DeviceKey
	if err := caller.UnmarshalText([]byte(strings.TrimSpace(admitted))); err != nil {
		return fmt.Errorf("-admit: %w", err)
	}
	node, err := startNode(ctx, relay, func(k tunnel.DeviceKey) bool { return k == caller })
	if err != nil {
		return err
	}
	defer node.Close()
	fmt.Fprintf(out, "node: relay %s\nnode address (give it to the caller):\n%s\n", node.hub.Relay().Name(), node.hub.Address().Reveal())
	<-ctx.Done()
	for key, path := range node.hub.Paths() {
		fmt.Fprintf(out, "node: the path of %s was %s %s\n", key, path.Kind, path.Relay)
	}
	return nil
}

func runCaller(ctx context.Context, runs int, in io.Reader, out io.Writer) error {
	key := tunnel.NewPrivateKey()
	text, err := key.Public().MarshalText()
	if err != nil {
		return err
	}
	fmt.Fprintf(out, "caller key (give it to the node with -admit):\n%s\npaste the node address and press Enter:\n", text)
	line, err := bufio.NewReader(in).ReadString('\n')
	if err != nil && line == "" {
		return fmt.Errorf("the node address: %w", err)
	}
	address, err := tunnel.ParseAddress(strings.TrimSpace(line))
	if err != nil {
		return err
	}
	c, err := newCaller(key, address, 60*time.Second)
	if err != nil {
		return err
	}
	defer c.Close()
	return measure(ctx, c, runs, out)
}

func since(start time.Time) string { return time.Since(start).Round(time.Millisecond).String() }
