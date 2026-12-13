package main

import (
	"context"
	"encoding/binary"
	"encoding/json"
	"io"
	"net"
	"net/netip"
	"time"

	"github.com/TheArctesian/anima/link/control"
	"github.com/TheArctesian/anima/link/devicelink"
	"github.com/TheArctesian/anima/link/devices"
	"github.com/TheArctesian/anima/link/dial"
	"github.com/TheArctesian/anima/link/tunnel"
)

// Keep deployment authority off the general-purpose dial socket.
func dataPorts(open dial.Opener) dial.Opener {
	return func(ctx context.Context, device netip.Addr, port uint16) (net.Conn, func(), error) {
		if port == devicelink.AndroidControlPort {
			return nil, nil, dial.ErrRefused
		}
		return open(ctx, device, port)
	}
}

type appCommand struct {
	Key    tunnel.DeviceKey `json:"key"`
	Action string           `json:"action"`
}

type appState struct {
	AlpineEnabled *bool    `json:"alpineEnabled,omitempty"`
	Running       []string `json:"running"`
	Active        string   `json:"active"`
	Installed     []string `json:"installed"`
	Bundled       []string `json:"bundled"`
	Paused        bool     `json:"paused"`
}

func androidApps(open dial.Opener, permitted *devices.Store) control.Verb {
	return func(ctx context.Context, args json.RawMessage) (any, error) {
		var cmd appCommand
		if err := control.Arguments(args, &cmd); err != nil {
			return nil, err
		}
		switch cmd.Action {
		case "status", "deploy-valkey", "deploy-caddy", "start-valkey", "start-caddy", "stop-valkey", "stop-caddy", "start-alpine", "stop-alpine":
		default:
			return nil, &control.Error{Code: control.CodeBadRequest, Message: "Unknown Android application action"}
		}
		address, ok := permitted.AddressOf(cmd.Key)
		if !ok {
			return nil, &control.Error{Code: "not_permitted", Message: "Device is not paired"}
		}
		ctx, cancel := context.WithTimeout(ctx, 20*time.Second)
		defer cancel()
		conn, release, err := open(ctx, address, devicelink.AndroidControlPort)
		if err != nil {
			return nil, &control.Error{Code: "unavailable", Message: "Connect the phone and enable remote deployments"}
		}
		defer release()
		defer conn.Close()
		deadline, _ := ctx.Deadline()
		_ = conn.SetDeadline(deadline)
		return exchangeApp(conn, cmd.Action)
	}
}

func exchangeApp(conn io.ReadWriter, action string) (appState, error) {
	var state appState
	uncertain := &control.Error{Code: "unknown_result", Message: "Check Android application status before retrying"}
	frame := append([]byte{'M', byte(len(action)), 0, 0, 0, 0}, action...)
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
	if n == 0 || n > 1024 {
		return state, uncertain
	}
	body := make([]byte, n)
	if _, err := io.ReadFull(conn, body); err != nil || json.Unmarshal(body, &state) != nil || state.Bundled == nil || state.Installed == nil {
		return state, uncertain
	}
	return state, nil
}
