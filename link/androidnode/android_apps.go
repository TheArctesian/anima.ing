package androidnode

import (
	"context"
	"encoding/binary"
	"encoding/json"
	"io"
	"net"
	"net/netip"
	"time"

	"github.com/TheArctesian/anima/link/control"
	"github.com/TheArctesian/anima/link/devices"
	"github.com/TheArctesian/anima/link/dial"
	"github.com/TheArctesian/anima/link/tunnel"
)

// DataPorts keeps deployment authority off the general-purpose dial socket.
func DataPorts(open dial.Opener) dial.Opener {
	return func(ctx context.Context, device netip.Addr, port uint16) (net.Conn, func(), error) {
		if port == AndroidControlPort {
			return nil, nil, dial.ErrRefused
		}
		return open(ctx, device, port)
	}
}

type appCommand struct {
	Job    json.RawMessage  `json:"job,omitempty"`
	Key    tunnel.DeviceKey `json:"key"`
	Action string           `json:"action"`
}

type appState struct {
	Jobs          []json.RawMessage `json:"jobs"`
	AlpineEnabled *bool             `json:"alpineEnabled,omitempty"`
	Running       []string          `json:"running"`
	Active        string            `json:"active"`
	Installed     []string          `json:"installed"`
	Bundled       []string          `json:"bundled"`
	Paused        bool              `json:"paused"`
}

// Applications handles paired operator requests over the private control socket.
func Applications(open dial.Opener, permitted *devices.Store) control.Verb {
	return func(ctx context.Context, args json.RawMessage) (any, error) {
		var cmd appCommand
		if err := control.Arguments(args, &cmd); err != nil {
			return nil, err
		}
		switch cmd.Action {
		case "submit-job", "cancel-job":
			if len(cmd.Job) == 0 || len(cmd.Job) > 65536 {
				return nil, &control.Error{Code: control.CodeBadRequest, Message: "Invalid job"}
			}
		case "jobs", "status", "deploy-valkey", "deploy-caddy", "start-valkey", "start-caddy", "stop-valkey", "stop-caddy", "start-alpine", "stop-alpine":
		default:
			return nil, &control.Error{Code: control.CodeBadRequest, Message: "Unknown Android application action"}
		}
		address, ok := permitted.AddressOf(cmd.Key)
		if !ok {
			return nil, &control.Error{Code: "not_permitted", Message: "Device is not paired"}
		}
		ctx, cancel := context.WithTimeout(ctx, 20*time.Second)
		defer cancel()
		conn, release, err := open(ctx, address, AndroidControlPort)
		if err != nil {
			return nil, &control.Error{Code: "unavailable", Message: "Connect the phone and enable remote deployments"}
		}
		defer release()
		defer conn.Close()
		deadline, _ := ctx.Deadline()
		_ = conn.SetDeadline(deadline)
		if cmd.Action == "jobs" || cmd.Action == "submit-job" || cmd.Action == "cancel-job" {
			return exchangeFrame(conn, cmd.Action, cmd.Job, 65536)
		}
		return exchangeApp(conn, cmd.Action)
	}
}

func exchangeApp(conn io.ReadWriter, action string) (appState, error) {
	return exchangeFrame(conn, action, nil, 1024)
}

func exchangeFrame(conn io.ReadWriter, action string, job []byte, limit uint32) (appState, error) {
	var state appState
	uncertain := &control.Error{Code: "unknown_result", Message: "Check Android application status before retrying"}
	frame := binary.BigEndian.AppendUint32([]byte{'M', byte(len(action))}, uint32(len(job)))
	frame = append(frame, action...)
	frame = append(frame, job...)
	if _, err := conn.Write(frame); err != nil {
		return state, uncertain
	}
	var header [6]byte
	if _, err := io.ReadFull(conn, header[:]); err != nil {
		return state, uncertain
	}
	switch binary.BigEndian.Uint16(header[:2]) {
	case 200:
	case 409:
		return state, &control.Error{Code: "conflict", Message: "Check the installed and active applications"}
	case 503:
		return state, &control.Error{Code: "paused", Message: "Android paused the workload"}
	case 404:
		return state, &control.Error{Code: "unsupported", Message: "Enable remote deployments on a compatible Android build"}
	default:
		return state, uncertain
	}
	n := binary.BigEndian.Uint32(header[2:])
	if n == 0 || n > limit {
		return state, uncertain
	}
	body := make([]byte, n)
	if _, err := io.ReadFull(conn, body); err != nil || json.Unmarshal(body, &state) != nil || state.Bundled == nil || state.Installed == nil {
		return state, uncertain
	}
	if limit > 1024 && state.Jobs == nil {
		return state, uncertain
	}
	return state, nil
}
