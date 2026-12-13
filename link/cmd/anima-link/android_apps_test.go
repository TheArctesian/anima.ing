package main

import (
	"bytes"
	"context"
	"encoding/binary"
	"errors"
	"net/netip"
	"testing"

	"github.com/TheArctesian/anima/link/control"
	"github.com/TheArctesian/anima/link/devicelink"
	"github.com/TheArctesian/anima/link/dial"
)

func TestAndroidOperatorOnly(t *testing.T) {
	_, _, err := dataPorts(nil)(context.Background(), netip.Addr{}, devicelink.AndroidControlPort)
	if !errors.Is(err, dial.ErrRefused) {
		t.Fatal("deployment port reachable through the general socket")
	}
	for _, args := range []string{`{"action":"remove-caddy"}`, `{"action":"deploy-caddy","args":"shell"}`, `{"action":"deploy-custom"}`} {
		_, err := androidApps(nil, nil)(context.Background(), []byte(args))
		var failure *control.Error
		if !errors.As(err, &failure) || failure.Code != control.CodeBadRequest {
			t.Fatal("unexpected command admitted")
		}
	}
}

func TestAndroidResponse(t *testing.T) {
	body := []byte(`{"active":"caddy","installed":["caddy"],"bundled":["caddy"],"paused":false}`)
	header := binary.BigEndian.AppendUint32([]byte{0, 200}, uint32(len(body)))
	buf := bytes.NewBuffer(append(header, body...))
	state, err := exchangeApp(buf, "deploy-caddy")
	if err != nil || state.AlpineEnabled != nil || state.Active != "caddy" || buf.String() != "M\x0c\x00\x00\x00\x00deploy-caddy" {
		t.Fatalf("wrong state or command: %v %q", err, buf)
	}
	for _, b := range [][]byte{{0, 200, 0, 0, 5, 0}, {0, 200, 0, 0, 0, 2, '{', '}'}, {1, 153, 0, 0, 0, 0}, {}} {
		if _, err := exchangeApp(bytes.NewBuffer(b), "status"); err == nil {
			t.Fatal("accepted invalid or refused reply")
		}
	}
}

func TestConcurrentAndroidResponse(t *testing.T) {
	body := []byte(`{"alpineEnabled":false,"active":"valkey","running":["valkey","caddy"],"installed":["valkey","caddy"],"bundled":["valkey","caddy"],"paused":false}`)
	header := binary.BigEndian.AppendUint32([]byte{0, 200}, uint32(len(body)))
	state, err := exchangeApp(bytes.NewBuffer(append(header, body...)), "status")
	if err != nil || state.AlpineEnabled == nil || *state.AlpineEnabled || len(state.Running) != 2 || state.Running[1] != "caddy" {
		t.Fatalf("missing concurrent apps: %+v %v", state, err)
	}
}

func TestAndroidPipeline(t *testing.T) {
	job := []byte(`{"steps":["sort"],"input":"apple"}`)
	body := []byte(`{"installed":[],"bundled":[],"jobs":[{"state":"running"}]}`)
	header := binary.BigEndian.AppendUint32([]byte{0, 200}, uint32(len(body)))
	buf := bytes.NewBuffer(append(header, body...))
	state, err := exchangeFrame(buf, "submit-job", job, 65536)
	frame := buf.Bytes()
	if err != nil || len(state.Jobs) != 1 || len(frame) != 16+len(job) || binary.BigEndian.Uint32(frame[2:6]) != uint32(len(job)) || string(frame[6:16]) != "submit-job" || !bytes.Equal(frame[16:], job) {
		t.Fatal("incorrect job transport")
	}
	if _, err = exchangeFrame(bytes.NewBuffer([]byte{0, 200, 0, 1, 0, 1}), "jobs", nil, 65536); err == nil {
		t.Fatal("accepted oversized history")
	}
}
