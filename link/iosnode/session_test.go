package iosnode

import (
	"encoding/binary"
	"encoding/json"
	"io"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/androidnode"
	"github.com/TheArctesian/anima/link/devicelink"
	"github.com/google/uuid"
)

func TestLocalConsent(t *testing.T) {
	var config devicelink.Config
	var epoch atomic.Uint64
	s := Attach(&config, epoch.Load)
	const port = androidnode.AndroidControlPort
	if config.PermitPort(port) != nil || s.Set(time.Now().Add(time.Minute)) {
		t.Fatal("background allowed")
	}
	epoch.Store(1)
	if s.Enabled() || !s.Set(time.Now().Add(time.Minute)) || config.PermitPort(port) == nil || config.PermitPort(22) != nil {
		t.Fatal("incorrect grant")
	}
	c, err := config.Service(port)
	if err != nil {
		t.Fatal(err)
	}
	defer c.Close()
	epoch.Store(2)
	if s.Enabled() {
		t.Fatal("consent survived app switch")
	}
	s.Set(time.Now().Add(time.Minute))
	if _, err = c.Write(append([]byte{'M', 4, 0, 0, 0, 0}, "jobs"...)); err != nil {
		t.Fatal(err)
	}
	var h [6]byte
	if _, err = io.ReadFull(c, h[:]); err != nil || binary.BigEndian.Uint16(h[:]) != 403 {
		t.Fatal("stale connection")
	}
	if s.Set(time.Now().Add(-time.Second)) {
		t.Fatal("expired grant")
	}
}

func TestJobs(t *testing.T) {
	s := Attach(&devicelink.Config{}, func() uint64 { return 1 })
	s.Set(time.Now().Add(time.Minute))
	r := request{ID: uuid.NewString(), Steps: []string{"lower", "sort", "unique"}, Input: "Zoo\napple\nApple\n"}
	body, _ := json.Marshal(r)
	if code, _ := s.reply(s.grant, "submit-job", body); code != 200 {
		t.Fatal(code)
	}
	if code, _ := s.reply(s.grant, "submit-job", body); code != 409 {
		t.Fatal("duplicate accepted")
	}
	for i := 0; i < 100; i++ {
		_, data := s.reply(s.grant, "jobs", nil)
		if strings.Contains(string(data), `"output":"YXBwbGUKem9vCg=="`) {
			break
		}
		if i == 99 {
			t.Fatal(string(data))
		}
		time.Sleep(time.Millisecond)
	}
	s.Set(time.Time{})
	if len(s.jobs) != 0 {
		t.Fatal("retained history")
	}
}
func TestBounds(t *testing.T) {
	s := Attach(&devicelink.Config{}, func() uint64 { return 1 })
	s.Set(time.Now().Add(time.Minute))
	for _, steps := range [][]string{nil, {"exec"}, {"gzip"}, make([]string, 17)} {
		b, _ := json.Marshal(request{ID: uuid.NewString(), Steps: steps})
		if code, _ := s.reply(s.grant, "submit-job", b); code != 400 {
			t.Fatal("bad job accepted")
		}
	}
	b, _ := json.Marshal(request{ID: uuid.NewString(), Steps: []string{"lines"}, Input: strings.Repeat("a", 4097)})
	if code, _ := s.reply(s.grant, "submit-job", b); code != 400 {
		t.Fatal("large job accepted")
	}
	if code, _ := s.reply(s.grant, "deploy-caddy", nil); code == 200 {
		t.Fatal("unsupported deployment")
	}
}
