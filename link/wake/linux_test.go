//go:build linux

package wake

import (
	"os"
	"path/filepath"
	"testing"
)

// netInterface is one interface in a description of the system.
type netInterface struct {
	name, kind string
	card       bool
}

func describe(t *testing.T, root string, iface netInterface) {
	t.Helper()
	name, kind, card := iface.name, iface.kind, iface.card
	folder := filepath.Join(root, name)
	if err := os.MkdirAll(folder, 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(folder, "type"), []byte(kind+"\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if card {
		if err := os.Mkdir(filepath.Join(folder, "device"), 0o755); err != nil {
			t.Fatal(err)
		}
	}
}

func TestTRL004LinuxTellsACardFromAnInterfaceWithNoCard(t *testing.T) {
	root := t.TempDir()
	for _, iface := range []netInterface{
		{"enp3s0", "1", true}, {"wlp2s0", "1", true}, {"br0", "1", false}, {"lan-bridge", "1", false},
		{"wg0", "65534", false}, {"lo", "772", false},
	} {
		describe(t, root, iface)
	}
	for name, want := range map[string]Kind{
		"enp3s0": KindPhysical, "wlp2s0": KindPhysical, "br0": KindVirtual, "lan-bridge": KindVirtual,
		"wg0": KindVirtual, "lo": KindVirtual, "gone": KindUnknown, "..": KindUnknown, "a/b": KindUnknown,
	} {
		if got := kindIn(root, name); got != want {
			t.Errorf("the kind of %q is %v, want %v", name, got, want)
		}
	}
}
