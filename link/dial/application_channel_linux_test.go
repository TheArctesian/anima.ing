//go:build linux

package dial_test

// Task H172 (disposable, review only): the existing Link request path (Desk, ParseRequest,
// Local.Give and Deliver) together with a synthetic protected end of the proposed mode of an
// application. The protected end is a transient socket in a reserved folder that permits only
// traversal. It proves one launch on the same stream before the first byte of the application.
// The protected end and the check in Local.Service are a model of the proposal, not production
// code. The record is docs/research/hosting/h172-link-channel.md (Section 10, with each assumption
// of the model: the test user is the pinned user, the folder is a host folder with no container
// mount, the owner record and its key are in memory with no live writer, a cancelled permit stands
// in the withdrawal of the applications program, and the reverse stream is never lost). Delete
// this file and application_matrix_linux_test.go when the tests of the real mode land (tasks T2
// and T4 of the record).

import (
	"context"
	"crypto/hmac"
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"io"
	"net"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"syscall"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/testpath"
)

const (
	proofLimit = 2 * time.Second
	greeting   = "application: hello\n"
)

var (
	theHub     = "link:sha256:" + strings.Repeat("ab", 32)
	anotherHub = "link:sha256:" + strings.Repeat("cd", 32)
	errNoProof = errors.New("h172: the protected end did not prove the recorded launch")
)

// launchRecord is what the machine owner verified for one launch, with the key of that launch.
type launchRecord struct {
	installation, deployment, container, launch, hub string
	port                                             uint16
	key                                              []byte
}

func newRecord(deployment, launch string, port uint16) launchRecord {
	key := make([]byte, 32)
	_, _ = rand.Read(key)
	return launchRecord{
		installation: "installation-1", deployment: deployment, container: "container-1", launch: launch,
		hub: theHub, port: port, key: key,
	}
}

// proof binds the challenge of one stream to each field that the owner verified.
func (r launchRecord) proof(nonce []byte) string {
	mac := hmac.New(sha256.New, r.key)
	mac.Write(nonce)
	for _, field := range []string{r.installation, r.deployment, r.container, r.launch, strconv.Itoa(int(r.port)), r.hub} {
		mac.Write([]byte{0})
		mac.Write([]byte(field))
	}
	return "proof " + r.launch + " " + hex.EncodeToString(mac.Sum(nil))
}

// protectedEnd is one launch of the protected end, with each stream that it took.
type protectedEnd struct {
	reserved, path string
	listener       net.Listener
	prove          func(nonce []byte) string
	hold           <-chan struct{}
	ended          chan chan struct{}
	mu             sync.Mutex
	open           []net.Conn
}

// startEnd starts a launch that answers each challenge with prove, after hold when hold is set.
// An empty proof is an uncertain startup: the end takes the stream and never proves.
func startEnd(t *testing.T, prove func([]byte) string, hold <-chan struct{}) *protectedEnd {
	t.Helper()
	folder, err := testpath.MkdirTemp("h172")
	if err != nil {
		t.Fatal(err)
	}
	reserved := filepath.Join(folder, "app")
	path := filepath.Join(reserved, "s")
	if err := os.Mkdir(reserved, 0o700); err != nil {
		t.Fatal(err)
	}
	listener, err := net.Listen("unix", path)
	if err == nil {
		err = errors.Join(os.Chmod(path, 0o660), os.Chmod(reserved, 0o111))
	}
	if err != nil {
		t.Fatal(err)
	}
	end := &protectedEnd{reserved: reserved, path: path, listener: listener, prove: prove, hold: hold, ended: make(chan chan struct{}, 16)}
	t.Cleanup(func() {
		end.stop()
		_ = os.Chmod(reserved, 0o700)
		_ = os.RemoveAll(folder)
	})
	go end.serve()
	return end
}

func (e *protectedEnd) serve() {
	for {
		conn, err := e.listener.Accept()
		if err != nil {
			return
		}
		e.mu.Lock()
		e.open = append(e.open, conn)
		e.mu.Unlock()
		ended := make(chan struct{})
		e.ended <- ended
		go e.answer(conn, ended)
	}
}

func (e *protectedEnd) answer(conn net.Conn, ended chan struct{}) {
	defer close(ended)
	defer conn.Close()
	_ = conn.SetDeadline(time.Now().Add(10 * time.Second))
	line, read := lineOf(conn)
	nonce, err := hex.DecodeString(strings.TrimPrefix(line, "challenge "))
	if !read || err != nil {
		return
	}
	if e.hold != nil {
		<-e.hold
	}
	proof := e.prove(nonce)
	if proof == "" {
		_, _ = io.Copy(io.Discard, conn)
		return
	}
	if _, err := io.WriteString(conn, proof+"\n"+greeting); err != nil {
		return
	}
	_ = conn.SetDeadline(time.Time{})
	_, _ = io.Copy(conn, conn)
}

// stop is the loss of the supervisor: the socket and each stream of the launch end.
func (e *protectedEnd) stop() {
	_ = e.listener.Close()
	e.mu.Lock()
	defer e.mu.Unlock()
	for _, conn := range e.open {
		_ = conn.Close()
	}
}

// check stands in Local.Service: it reaches only the protected end of the recorded launch, and
// never a TCP port. It expects the proof for the fingerprint of its own hub, not the one that the
// record names, so a launch that the owner recorded for a different hub fails the proof.
func check(record launchRecord, path string) func(uint16) (net.Conn, error) {
	record.hub = theHub
	return func(port uint16) (net.Conn, error) {
		if port != record.port || !onlyTraversal(filepath.Dir(path)) {
			return nil, errNoProof
		}
		conn, err := net.DialTimeout("unix", path, time.Second)
		if err != nil {
			return nil, errNoProof
		}
		if !fromOwner(conn) || !proven(conn, record) {
			conn.Close()
			return nil, errNoProof
		}
		return conn, nil
	}
}

func onlyTraversal(folder string) bool {
	stat, err := os.Lstat(folder)
	return err == nil && stat.IsDir() && stat.Mode().Perm()&^0o111 == 0
}

// fromOwner checks the pinned user of the protected end; the test runs as that user.
func fromOwner(conn net.Conn) bool {
	unix, ok := conn.(*net.UnixConn)
	if !ok {
		return false
	}
	raw, err := unix.SyscallConn()
	owner := false
	if err == nil {
		_ = raw.Control(func(fd uintptr) {
			cred, e := syscall.GetsockoptUcred(int(fd), syscall.SOL_SOCKET, syscall.SO_PEERCRED)
			owner = e == nil && int(cred.Uid) == os.Getuid()
		})
	}
	return owner
}

func proven(conn net.Conn, record launchRecord) bool {
	nonce := make([]byte, 32)
	_, _ = rand.Read(nonce)
	_ = conn.SetDeadline(time.Now().Add(proofLimit))
	defer func() { _ = conn.SetDeadline(time.Time{}) }()
	if _, err := io.WriteString(conn, "challenge "+hex.EncodeToString(nonce)+"\n"); err != nil {
		return false
	}
	line, read := lineOf(conn)
	return read && hmac.Equal([]byte(line), []byte(record.proof(nonce)))
}

// lineOf reads one line a byte at a time, so the bytes after it stay on the stream.
func lineOf(conn net.Conn) (string, bool) {
	line := make([]byte, 0, 256)
	one := make([]byte, 1)
	for len(line) < 256 {
		if _, err := io.ReadFull(conn, one); err != nil {
			return "", false
		}
		if one[0] == '\n' {
			return string(line), true
		}
		line = append(line, one[0])
	}
	return "", false
}

func permitOnly(grant context.Context, port uint16) func(uint16) context.Context {
	return func(asked uint16) context.Context {
		if asked == port {
			return grant
		}
		return nil
	}
}

// channelBench is the existing hub desk and device with the check of the record in Local.Service.
func channelBench(t *testing.T, record launchRecord, end *protectedEnd) *bench {
	t.Helper()
	b := newBench(t, nil)
	b.permit = permitOnly(context.Background(), record.port)
	b.service = check(record, end.path)
	return b
}

func readGreeting(t *testing.T, stream net.Conn) {
	t.Helper()
	_ = stream.SetReadDeadline(time.Now().Add(5 * time.Second))
	got := make([]byte, len(greeting))
	if _, err := io.ReadFull(stream, got); err != nil || string(got) != greeting {
		t.Fatalf("the first bytes for the hub are %q, %v; want the greeting of the application", got, err)
	}
	_ = stream.SetReadDeadline(time.Time{})
}

func streamEndsWithin(t *testing.T, stream net.Conn, limit time.Duration) {
	t.Helper()
	_ = stream.SetReadDeadline(time.Now().Add(limit))
	var timeout net.Error
	if _, err := stream.Read(make([]byte, 1)); err == nil || (errors.As(err, &timeout) && timeout.Timeout()) {
		t.Fatalf("the stream of the hub stayed open for %v: %v", limit, err)
	}
}

// endedWithin waits for the next stream that the protected end took to end.
func endedWithin(t *testing.T, end *protectedEnd, limit time.Duration) {
	t.Helper()
	select {
	case ended := <-end.ended:
		select {
		case <-ended:
		case <-time.After(limit):
			t.Fatalf("the protected end still held its stream after %v", limit)
		}
	case <-time.After(limit):
		t.Fatal("the protected end took no stream")
	}
}
