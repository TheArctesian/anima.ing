package relaymove_test

import (
	"errors"
	"io"
	"log/slog"
	"path/filepath"
	"slices"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/devices"
	"github.com/TheArctesian/anima/link/identity"
	"github.com/TheArctesian/anima/link/relaymove"
	"github.com/TheArctesian/anima/link/statedir"
	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
)

func TestMain(m *testing.M) { testbed.Main(m) }

const day = 24 * time.Hour

// site is the saved state of one hub, with a clock that the test turns.
type site struct {
	now     time.Time
	dir     *statedir.Dir
	devices *devices.Store
	mover   *relaymove.Mover
}

func relay(t *testing.T, name string) tunnel.Relay {
	t.Helper()
	named, err := tunnel.OwnRelay(name)
	if err != nil {
		t.Fatal(err)
	}
	return named
}

// newSite is a hub that started before on relay old.example.
func newSite(t *testing.T) *site {
	t.Helper()
	dir, err := statedir.Open(filepath.Join(t.TempDir(), "s"))
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { dir.Close() })
	s := &site{now: time.Date(2026, 12, 3, 9, 0, 0, 0, time.UTC), dir: dir}
	clock := func() time.Time { return s.now }
	if s.devices, err = devices.Open(dir, clock); err != nil {
		t.Fatal(err)
	}
	s.mover = &relaymove.Mover{Dir: dir, Devices: s.devices, Now: clock, Log: slog.New(slog.NewTextHandler(io.Discard, nil))}
	must(t, s.mover.Given(relay(t, "old.example")))
	return s
}

func must(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

// device permits a device that connected now.
func (s *site) device(t *testing.T, name string) tunnel.DeviceKey {
	t.Helper()
	key := tunnel.NewPrivateKey().Public()
	_, err := s.devices.Permit(devices.Device{Key: key, Name: name})
	must(t, err)
	must(t, s.devices.Connected(key, s.now))
	return key
}

func (s *site) reads(t *testing.T, key tunnel.DeviceKey) {
	t.Helper()
	must(t, s.devices.ReadNotice(key, s.saved(t).Move.Announced))
}

func (s *site) saved(t *testing.T) identity.Hub {
	t.Helper()
	hub, err := identity.LoadHub(s.dir)
	must(t, err)
	return hub
}

func (s *site) check(t *testing.T) bool {
	t.Helper()
	moved, err := s.mover.Check()
	must(t, err)
	return moved
}

// on reports the relay of the hub and the steps of its events.
func (s *site) on(t *testing.T) (name string, steps []string) {
	t.Helper()
	hub := s.saved(t)
	for _, event := range hub.Move.Events {
		steps = append(steps, event.Step)
	}
	return hub.Relay.Name(), steps
}

func (s *site) expect(t *testing.T, name string, steps ...string) {
	t.Helper()
	got, events := s.on(t)
	if got != name || !slices.Equal(events, steps) {
		t.Errorf("relay %s with events %v, want %s with %v", got, events, name, steps)
	}
}

func TestHMD079ADifferentRelayIsAnnouncedAndTheHubStaysOnItsOwn(t *testing.T) {
	s := newSite(t)
	s.expect(t, "old.example")
	s.device(t, "laptop")

	must(t, s.mover.Given(relay(t, "new.example")))

	s.expect(t, "old.example", relaymove.Started)
	if next := s.saved(t).NextRelay.Name(); next != "new.example" {
		t.Fatalf("the announced relay = %q, want new.example", next)
	}
	// A later start with the same relay does not start the period again.
	since := s.saved(t).Move.Announced
	s.now = s.now.Add(day)
	must(t, s.mover.Given(relay(t, "new.example")))
	if got := s.saved(t).Move.Announced; !got.Equal(since) {
		t.Errorf("the announce period started again: %v, want %v", got, since)
	}
	s.expect(t, "old.example", relaymove.Started)
}

func TestHMD079TheSavedRelayGivenAgainCancelsTheMove(t *testing.T) {
	s := newSite(t)
	s.device(t, "laptop")
	must(t, s.mover.Given(relay(t, "new.example")))

	must(t, s.mover.Given(relay(t, "old.example")))

	s.expect(t, "old.example", relaymove.Started, relaymove.Cancelled)
	s.now = s.now.Add(8 * day)
	if s.check(t) {
		t.Error("a cancelled move switched the relay")
	}
}

func TestHMD080TheSwitchComesWhenEachRecentDeviceReadTheNotice(t *testing.T) {
	s := newSite(t)
	s.device(t, "away for months")
	s.now = s.now.Add(31 * day)
	laptop, phone := s.device(t, "laptop"), s.device(t, "phone")
	must(t, s.mover.Given(relay(t, "new.example")))

	s.reads(t, laptop)
	if s.check(t) {
		t.Fatal("the hub switched before the phone read the notice")
	}
	s.reads(t, phone)
	if !s.check(t) {
		t.Fatal("the hub did not switch although each device of the last 30 days read the notice")
	}

	s.expect(t, "new.example", relaymove.Started)
}

func TestHMD080TheSwitchComesAtTheEndOfThePeriod(t *testing.T) {
	s := newSite(t)
	s.device(t, "never reads")
	must(t, s.mover.Given(relay(t, "new.example")))

	s.now = s.now.Add(relaymove.AnnouncePeriod - time.Minute)
	if s.check(t) {
		t.Fatal("the hub switched before the end of the period")
	}
	s.now = s.now.Add(time.Minute)
	if !s.check(t) {
		t.Fatal("the hub did not switch at the end of the period")
	}

	s.expect(t, "new.example", relaymove.Started)
}

func TestHMD080ADeviceWithNoRecordedConnectionIsWaitedFor(t *testing.T) {
	s := newSite(t)
	_, err := s.devices.Permit(devices.Device{Key: tunnel.NewPrivateKey().Public(), Name: "permitted by an earlier version"})
	must(t, err)
	must(t, s.mover.Given(relay(t, "new.example")))

	if s.check(t) {
		t.Error("the hub switched although it does not know when the device last connected")
	}
}

// switchedSite is a hub that moved to new.example by itself and whose one device is not on it yet.
func switchedSite(t *testing.T) (*site, tunnel.DeviceKey) {
	t.Helper()
	s := newSite(t)
	laptop := s.device(t, "laptop")
	must(t, s.mover.Given(relay(t, "new.example")))
	s.reads(t, laptop)
	s.now = s.now.Add(time.Minute)
	if !s.check(t) {
		t.Fatal("the hub did not switch")
	}
	return s, laptop
}

func (s *site) fails(t *testing.T) relaymove.After {
	t.Helper()
	after, err := s.mover.StartFailed()
	must(t, err)
	return after
}

func TestHMD081ThreeFailedStartsInTenMinutesTakeTheHubBack(t *testing.T) {
	s, _ := switchedSite(t)

	for _, want := range []relaymove.After{relaymove.Retry, relaymove.Retry} {
		if got := s.fails(t); got != want {
			t.Fatalf("after a failed start = %v, want %v", got, want)
		}
		s.now = s.now.Add(time.Minute)
	}
	if got := s.fails(t); got != relaymove.Back {
		t.Fatalf("after the third failed start = %v, want Back", got)
	}

	s.expect(t, "old.example", relaymove.Started, relaymove.WentBack)
	if got := s.fails(t); got != relaymove.GiveUp {
		t.Errorf("a failed start on the relay of before = %v, want GiveUp", got)
	}
	// The next starts still give the refused relay: it is not tried again for one announce period.
	must(t, s.mover.Given(relay(t, "new.example")))
	s.expect(t, "old.example", relaymove.Started, relaymove.WentBack)
	s.now = s.now.Add(relaymove.AnnouncePeriod)
	must(t, s.mover.Given(relay(t, "new.example")))
	s.expect(t, "old.example", relaymove.Started, relaymove.WentBack, relaymove.Started)
}

func TestHMD081FailedStartsFarApartDoNotTakeTheHubBack(t *testing.T) {
	s, _ := switchedSite(t)

	for range 5 {
		if got := s.fails(t); got != relaymove.Retry {
			t.Fatalf("a failed start = %v, want Retry", got)
		}
		s.now = s.now.Add(6 * time.Minute)
	}

	s.expect(t, "new.example", relaymove.Started)
}

func TestHMD081AStartOnTheNewRelayEndsTheMoveAndADeviceThereEndsTheWayBack(t *testing.T) {
	s, laptop := switchedSite(t)

	must(t, s.mover.Landed())
	must(t, s.mover.Landed())
	s.expect(t, "new.example", relaymove.Started, relaymove.Ended)
	s.check(t)
	if s.saved(t).Move.Before.Name() != "old.example" {
		t.Fatal("the hub forgot the relay of before although no device is on the new one")
	}

	s.now = s.now.Add(time.Minute)
	must(t, s.devices.Connected(laptop, s.saved(t).Move.Switched))
	s.check(t)

	for range 3 {
		if got := s.fails(t); got != relaymove.GiveUp {
			t.Fatalf("a failed start after a device answered = %v, want GiveUp", got)
		}
	}
	s.expect(t, "new.example", relaymove.Started, relaymove.Ended)
}

func TestHMD081ASecondSwitchThatNoDeviceFollowedKeepsTheFirstRelayOfBefore(t *testing.T) {
	s, _ := switchedSite(t)
	must(t, s.mover.Given(relay(t, "third.example")))
	s.now = s.now.Add(relaymove.AnnouncePeriod)
	if !s.check(t) {
		t.Fatal("the hub did not switch")
	}

	if before := s.saved(t).Move.Before.Name(); before != "old.example" {
		t.Errorf("the relay of before = %q, want old.example, where the devices still are", before)
	}
}

func TestLNK007TheOperatorsOwnAnnouncementDoesNotSwitchByItself(t *testing.T) {
	s := newSite(t)
	must(t, s.mover.Announce(relay(t, "new.example")))

	s.now = s.now.Add(2 * relaymove.AnnouncePeriod)
	if s.check(t) {
		t.Fatal("the hub switched an announcement of the operator by itself")
	}
	moved, err := s.mover.Switch()
	must(t, err)
	if moved.Name() != "new.example" {
		t.Errorf("Switch = %q", moved.Name())
	}
	if got := s.fails(t); got != relaymove.GiveUp {
		t.Errorf("a failed start after the operator's switch = %v, want GiveUp: it has no way back", got)
	}
	if _, err := s.mover.Switch(); !errors.Is(err, identity.ErrNoNextRelay) {
		t.Errorf("Switch with nothing announced = %v", err)
	}
	s.expect(t, "new.example")
}

func TestHMD079ReplaceTakesTheRelayAtOnce(t *testing.T) {
	s := newSite(t)
	s.device(t, "laptop")
	must(t, s.mover.Given(relay(t, "new.example")))

	must(t, s.mover.Replace(relay(t, "other.example")))

	s.expect(t, "other.example", relaymove.Started, relaymove.Cancelled)
	if hub := s.saved(t); !hub.NextRelay.IsZero() || !hub.Move.Announced.IsZero() {
		t.Error("a move still waits after the relay was replaced")
	}
}
