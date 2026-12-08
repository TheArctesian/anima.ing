package statedir

import (
	"os"
	"path/filepath"
	"testing"
	"time"
)

func TestWindowsControlSocket(t *testing.T) {
	root, err := os.MkdirTemp("", "sock")
	if err != nil {
		t.Fatal(err)
	}
	defer os.RemoveAll(root)
	dir, err := Open(filepath.Join(root, "state"))
	if err != nil {
		t.Fatal(err)
	}
	defer dir.Close()
	listener, err := dir.Listen("control.sock")
	if err != nil {
		t.Fatal(err)
	}
	defer listener.Close()
	conn, err := DialOwned(filepath.Join(root, "state", "control.sock"), time.Second)
	if err != nil {
		t.Fatal(err)
	}
	conn.Close()
}
