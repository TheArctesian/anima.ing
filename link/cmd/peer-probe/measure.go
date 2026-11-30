package main

import (
	"context"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"slices"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
)

const bulkBytes = 16 << 20

// caller is a device that sends model requests to the model port of a node.
type caller struct {
	device *tunnel.Device
	kept   *http.Client // one stream, used again by each request
	fresh  *http.Client // a new stream for each request
}

func newCaller(key tunnel.PrivateKey, address tunnel.Address, timeout time.Duration) (*caller, error) {
	device, err := tunnel.NewDevice(tunnel.DeviceConfig{Key: key, Hub: address})
	if err != nil {
		return nil, err
	}
	dial := func(ctx context.Context, _, _ string) (net.Conn, error) { return device.Dial(ctx, modelPort) }
	return &caller{
		device: device,
		kept:   &http.Client{Timeout: timeout, Transport: &http.Transport{DialContext: dial}},
		fresh:  &http.Client{Timeout: timeout, Transport: &http.Transport{DialContext: dial, DisableKeepAlives: true}},
	}, nil
}

func (c *caller) Close() error { return c.device.Close() }

// timing is one request: the time to the first byte of the answer and to its end.
type timing struct{ first, all time.Duration }

func request(ctx context.Context, client *http.Client, path string) (timing, error) {
	start := time.Now()
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, "http://node"+path, nil)
	if err != nil {
		return timing{}, err
	}
	resp, err := client.Do(req)
	if err != nil {
		return timing{}, err
	}
	defer resp.Body.Close()
	one := make([]byte, 1)
	if _, err := io.ReadFull(resp.Body, one); err != nil {
		return timing{}, err
	}
	first := time.Since(start)
	if _, err := io.Copy(io.Discard, resp.Body); err != nil {
		return timing{}, err
	}
	return timing{first: first, all: time.Since(start)}, nil
}

// measure sends the series of the spike and prints each result.
func measure(ctx context.Context, c *caller, runs int, out io.Writer) error {
	cold, err := request(ctx, c.kept, "/stream")
	if err != nil {
		return fmt.Errorf("the first request: %w", err)
	}
	fmt.Fprintf(out, "cold: first byte %s, 64 tokens %s (the tunnel starts here)\n", round(cold.first), round(cold.all))
	printPath(ctx, c.device, out)
	for _, series := range []struct {
		name   string
		client *http.Client
	}{{"kept stream", c.kept}, {"new stream each", c.fresh}} {
		var timings []timing
		for range runs {
			t, err := request(ctx, series.client, "/stream")
			if err != nil {
				return fmt.Errorf("%s: %w", series.name, err)
			}
			timings = append(timings, t)
		}
		fmt.Fprintf(out, "%s, %d runs: first byte %s; 64 tokens %s\n", series.name, runs,
			spread(timings, func(t timing) time.Duration { return t.first }),
			spread(timings, func(t timing) time.Duration { return t.all }))
	}
	bulk, err := request(ctx, c.kept, fmt.Sprintf("/bulk?bytes=%d", bulkBytes))
	if err != nil {
		return fmt.Errorf("bulk: %w", err)
	}
	fmt.Fprintf(out, "bulk: %d MiB in %s, %.1f MB/s\n", bulkBytes>>20, round(bulk.all), float64(bulkBytes)/bulk.all.Seconds()/1e6)
	printPath(ctx, c.device, out)
	return nil
}

// printPath pings the node ten times and prints the path of the last answer with the median round trip.
func printPath(ctx context.Context, device *tunnel.Device, out io.Writer) {
	var trips []timing
	var path tunnel.Path
	for range 10 {
		pingCtx, cancel := context.WithTimeout(ctx, 5*time.Second)
		p, err := device.Path(pingCtx)
		cancel()
		if err == nil {
			path = p
			trips = append(trips, timing{all: p.Latency})
		}
	}
	if len(trips) == 0 {
		fmt.Fprintln(out, "path: no answer to a ping")
		return
	}
	fmt.Fprintf(out, "path: %s, ping %s\n", path.Kind, spread(trips, func(t timing) time.Duration { return t.all }))
}

// failures runs the failure cases of the spike against a running node.
func failures(ctx context.Context, n *node, callerKey tunnel.PrivateKey, out io.Writer) error {
	stranger, err := newCaller(tunnel.NewPrivateKey(), n.hub.Address(), 10*time.Second)
	if err != nil {
		return err
	}
	start := time.Now()
	_, err = request(ctx, stranger.kept, "/stream")
	fmt.Fprintf(out, "failure, a caller that the node did not admit: %s after %s\n", outcome(err), since(start))
	_ = stranger.Close()

	c, err := newCaller(callerKey, n.hub.Address(), 60*time.Second)
	if err != nil {
		return err
	}
	defer c.Close()
	dialCtx, cancel := context.WithTimeout(ctx, 10*time.Second)
	start = time.Now()
	_, err = c.device.Dial(dialCtx, modelPort+1)
	cancel()
	fmt.Fprintf(out, "failure, a port that the node does not open: %s after %s\n", outcome(err), since(start))

	return stopMidStream(ctx, n, c, out)
}

// stopMidStream stops the node while it streams, and prints how long the caller takes to see the end.
func stopMidStream(ctx context.Context, n *node, c *caller, out io.Writer) error {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, "http://node/stream?chunks=1200&gap=50", nil)
	if err != nil {
		return err
	}
	resp, err := c.kept.Do(req)
	if err != nil {
		return fmt.Errorf("the stream before the stop: %w", err)
	}
	defer resp.Body.Close()
	if _, err := io.ReadFull(resp.Body, make([]byte, 64)); err != nil {
		return fmt.Errorf("the stream before the stop: %w", err)
	}
	stopped := time.Now()
	if err := n.Close(); err != nil {
		fmt.Fprintf(out, "the node's stop: %v\n", err)
	}
	_, err = io.Copy(io.Discard, resp.Body)
	fmt.Fprintf(out, "failure, the node stops in a stream: %s after %s\n", outcome(err), since(stopped))
	return nil
}

func outcome(err error) string {
	var timeout interface{ Timeout() bool }
	switch {
	case err == nil:
		return "no error (an answer or a clean end)"
	case errors.As(err, &timeout) && timeout.Timeout(), errors.Is(err, context.DeadlineExceeded):
		return "no answer (timeout)"
	default:
		return "error: " + err.Error()
	}
}

func spread(timings []timing, of func(timing) time.Duration) string {
	values := make([]time.Duration, 0, len(timings))
	for _, t := range timings {
		values = append(values, of(t))
	}
	slices.Sort(values)
	at := func(share float64) time.Duration { return values[min(len(values)-1, int(share*float64(len(values))))] }
	return fmt.Sprintf("median %s, p90 %s, max %s", round(at(0.5)), round(at(0.9)), round(values[len(values)-1]))
}

func round(d time.Duration) time.Duration {
	if d < time.Millisecond {
		return d.Round(10 * time.Microsecond)
	}
	return d.Round(100 * time.Microsecond)
}
