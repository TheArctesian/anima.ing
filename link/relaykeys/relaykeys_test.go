package relaykeys_test

import (
	"errors"
	"fmt"
	"net/netip"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/devicelink"
	"github.com/TheArctesian/anima/link/dial"
	"github.com/TheArctesian/anima/link/relaykeys"
	"github.com/TheArctesian/anima/link/tunnel"
)

func TestHMD096TheRelayHoldsEachKeyBeforeThatKeyConnects(t *testing.T) {
	s := startSite(t)
	invite := s.invite(t)
	if got := s.controller.kinds(); got["hub"] != 1 || got["check"] != 1 || got["invite"] != 1 || got["until"] != 1 || got["device"] != 0 {
		t.Errorf("the list with one open invite is %v, want the hub, the check and the invite with its end", got)
	}
	if err := s.link.CancelInvite(invite.TemporaryKey().Public().Fingerprint()); err != nil {
		t.Fatal(err)
	}
	eventually(t, "a cancelled invite leaves the list", func() bool { return s.controller.kinds()["invite"] == 0 })

	// A join, a connection, one report in each 24 hours, and a renewal.
	first := s.joined(t)
	old := first.saved().Key.Public()
	taken, _ := s.controller.counts()
	s.clock.advance(24 * time.Hour)
	eventually(t, "the hub reports again after 24 hours with no change", func() bool {
		now, _ := s.controller.counts()
		return now > taken
	})
	s.clock.advance(150 * days)
	eventually(t, "the device renews its key", func() bool { return first.saved().Key.Public() != old })
	if !s.controller.toldFirst(first.saved().Key.Public()) {
		t.Error("the hub saved the next key before the controller held it")
	}
	first.reaches(t)
	eventually(t, "the replaced key leaves the list", func() bool { return !s.controller.admits(old) })

	// A removal.
	renewed := first.saved().Key.Public()
	first.link.Close()
	if _, err := s.link.Revoke(renewed); err != nil {
		t.Fatal(err)
	}
	eventually(t, "a removed device leaves the list, so the relay refuses it", func() bool { return !s.controller.admits(renewed) })

	whileTheControllerIsDown(t, s)
	if strings.Contains(s.log.String(), hubToken) {
		t.Error("the log holds the token of the hub")
	}
}

// whileTheControllerIsDown holds the steps that the hub must refuse, and what still happens.
func whileTheControllerIsDown(t *testing.T, s site) {
	t.Helper()
	second := s.joined(t)
	key := second.saved().Key.Public()
	late := s.invite(t)
	s.controller.stop(true)

	var refusal *relaykeys.Refused
	if _, _, err := s.link.Invite(t.Context(), "phone"); !errors.As(err, &refusal) {
		t.Errorf("an invite with no controller: %v, want a refusal", err)
	}
	if open := s.invites.All(s.clock.Now()); len(open) != 1 {
		t.Errorf("%d invites are open, want only the one that was given before", len(open))
	}
	if _, err := join(t, late); !errors.Is(err, devicelink.ErrRefused) || !strings.Contains(err.Error(), "the relay did not take the key") {
		t.Errorf("a join with no controller: %v", err)
	}
	if count := s.devices.Count(); count != 1 {
		t.Errorf("the hub permits %d devices, want only the one that joined before", count)
	}

	_, refusedBefore := s.controller.counts()
	s.clock.advance(151 * days)
	eventually(t, "the device asks to renew", func() bool {
		_, refused := s.controller.counts()
		return refused > refusedBefore+1
	})
	if all := s.devices.All(); all[0].Key != key || !all[0].NextKey.IsZero() {
		t.Error("a renewal that the relay did not take changed the keys of the device")
	}
	second.reaches(t)

	// A removal applies on the hub at once, and reaches the controller when the hub reports again.
	second.link.Close()
	if _, err := s.link.Revoke(key); err != nil {
		t.Fatal(err)
	}
	if s.devices.Permits(key) || !s.controller.admits(key) {
		t.Error("with the controller down, the removal must apply on the hub, and the controller keeps its old list")
	}
	s.controller.stop(false)
	s.clock.advance(5 * time.Minute)
	eventually(t, "the hub reports again by itself", func() bool { return !s.controller.admits(key) })
	if !strings.Contains(s.log.String(), "did not take the keys") {
		t.Error("the log does not say that a report was not taken")
	}
}

func TestDRS011ARelayThatKnowsItsKeysCarriesNoDirectSession(t *testing.T) {
	s := startSite(t)
	s.joined(t)
	asked := dial.Showing{
		Device: netip.MustParseAddr("fd41:4e49:4d41::7"), Client: s.devices.All()[0].Address, Viewer: tunnel.NewPrivateKey().Public(),
	}
	_, _, err := s.link.OpenSession(t.Context(), asked)
	if !errors.Is(err, dial.ErrRefused) {
		t.Fatalf("OpenSession gave %v, want ErrRefused", err)
	}
}

func TestHMD094AControllerIsAnHTTPSAddressAndATokenInAFile(t *testing.T) {
	folder := t.TempDir()
	file := func(name, content string) string {
		path := filepath.Join(folder, name)
		if err := os.WriteFile(path, []byte(content), 0o600); err != nil {
			t.Fatal(err)
		}
		return path
	}
	good := file("token", hubToken)
	for name, given := range map[string]struct{ address, tokenFile string }{
		"no TLS":                 {"http://controller.example", good},
		"a user in the address":  {"https://user@controller.example", good},
		"a query":                {"https://controller.example?hub=1", good},
		"a relative token file":  {"https://controller.example", "token"},
		"an empty token file":    {"https://controller.example", file("empty", "\n")},
		"two words for a header": {"https://controller.example", file("words", "one two")},
		"no token file":          {"https://controller.example", filepath.Join(folder, "absent")},
	} {
		if _, err := relaykeys.NewController(given.address, given.tokenFile); err == nil {
			t.Errorf("%s was taken", name)
		} else if strings.Contains(err.Error(), hubToken) || strings.Contains(err.Error(), "one two") {
			t.Errorf("%s: the error holds the token: %v", name, err)
		}
	}
	to, err := relaykeys.NewController("https://controller.example", good)
	if err != nil {
		t.Fatal(err)
	}
	if shown := fmt.Sprintf("%v %+v %#v", to, to, struct{ C relaykeys.Controller }{to}); strings.Contains(shown, hubToken) {
		t.Errorf("a printed controller holds the token: %s", shown)
	}
}
