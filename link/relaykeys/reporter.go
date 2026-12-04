package relaykeys

import (
	"context"
	"io"
	"log/slog"
	"maps"
	"net/http"
	"slices"
	"sync"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
)

const (
	// again keeps one report inside each 24 hours.
	again     = 23 * time.Hour
	firstWait = 5 * time.Second
	// longestWait is one step of the watch less than the 5 minutes of the contract.
	longestWait  = 4*time.Minute + 30*time.Second
	longestAsked = time.Hour
)

// Reporter sends the keys of one hub link to its controller. A nil Reporter has no controller and does nothing.
type Reporter struct {
	to      Controller
	hub     Hub
	log     *slog.Logger
	client  *http.Client
	changed chan struct{}
	// sending keeps one report on the way at a time, so that an older list cannot pass a newer one.
	sending sync.Mutex

	mu   sync.Mutex
	held map[tunnel.DeviceKey]int
	last outcome
}

type outcome struct {
	// taken is the last list that the controller took, at the time at.
	taken []entry
	at    time.Time
	// wait grows with each report that is not taken; retry is zero after one that is.
	wait  time.Duration
	retry time.Time
}

// New returns the reporter of one hub, or nil when no controller is given.
func New(to Controller, hub Hub, log *slog.Logger) *Reporter {
	if to.IsZero() {
		return nil
	}
	if log == nil {
		log = slog.New(slog.NewTextHandler(io.Discard, nil))
	}
	return &Reporter{
		to: to, hub: hub, log: log, changed: make(chan struct{}, 1), held: map[tunnel.DeviceKey]int{},
		client: &http.Client{CheckRedirect: noRedirect},
	}
}

// Report sends the whole list now, and returns nil when the relay admits each key of it (a *Refused otherwise).
func (r *Reporter) Report(ctx context.Context) error {
	if r == nil {
		return nil
	}
	r.sending.Lock()
	defer r.sending.Unlock()
	now := r.hub.Now()
	keys := r.list(now)
	asked, err := r.to.put(ctx, r.client, keys)
	r.mu.Lock()
	defer r.mu.Unlock()
	if err == nil {
		r.last = outcome{taken: keys, at: now}
		return nil
	}
	if ctx.Err() == nil {
		r.last.wait = min(max(2*r.last.wait, firstWait), longestWait)
		r.last.retry = now.Add(max(r.last.wait, asked))
		r.log.Warn("the relay controller did not take the keys of the hub", "cause", err)
	}
	return err
}

// Hold reports the list with a key that the hub has not saved yet (HMD-096). The caller saves the key only
// when err is nil, and calls release in each case.
func (r *Reporter) Hold(ctx context.Context, key tunnel.DeviceKey) (release func(), err error) {
	if r == nil {
		return func() {}, nil
	}
	r.mu.Lock()
	r.held[key]++
	r.mu.Unlock()
	release = sync.OnceFunc(func() {
		r.mu.Lock()
		if r.held[key]--; r.held[key] <= 0 {
			delete(r.held, key)
		}
		r.mu.Unlock()
		r.Changed()
	})
	return release, r.Report(ctx)
}

// Changed makes a watching reporter look at the list now, after a key left it.
func (r *Reporter) Changed() {
	if r == nil {
		return
	}
	select {
	case r.changed <- struct{}{}:
	default:
	}
}

// Watch reports until stopped closes: after a change of the list, again after a report that was not taken,
// and one time in each 24 hours. It looks each step, which also finds a key that expired.
func (r *Reporter) Watch(stopped <-chan struct{}, step time.Duration) {
	if r == nil {
		return
	}
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	go func() {
		select {
		case <-stopped:
			cancel()
		case <-ctx.Done():
		}
	}()
	ticker := time.NewTicker(step)
	defer ticker.Stop()
	for {
		select {
		case <-stopped:
			return
		case <-ticker.C:
		case <-r.changed:
		}
		if r.due() {
			_ = r.Report(ctx) // Report logs a list that was not taken
		}
	}
}

func (r *Reporter) due() bool {
	now := r.hub.Now()
	keys := r.list(now)
	r.mu.Lock()
	defer r.mu.Unlock()
	if !r.last.retry.IsZero() {
		return !now.Before(r.last.retry)
	}
	return !sameList(keys, r.last.taken) || now.Sub(r.last.at) >= again
}

func (r *Reporter) list(now time.Time) []entry {
	r.mu.Lock()
	held := slices.Collect(maps.Keys(r.held))
	r.mu.Unlock()
	return r.hub.list(held, now)
}
