//! guacd's answers to a join of a live VNC connection, recorded from `guacamole/guacd:1.6.0`
//! against a fake RFB server (K4 Sections 3 and 10, GW-014, RA-035).

use guac_protocol::{
    ArgValues, ConnectParams, Decoder, Display, Handshake, HandshakeStep, Instruction, encode,
};
use serde_json::Value;

const JOIN_ARGS: &[u8] = include_bytes!("fixtures/guacd-1.6.0-vnc-join-args.guac");
const READY: &[u8] = include_bytes!("fixtures/guacd-1.6.0-vnc-ready.guac");
/// What a read-only joiner received from its `ready` through its first `sync`.
const OPENING: &[u8] = include_bytes!("fixtures/guacd-1.6.0-vnc-join-opening.guac");
/// A run with no `sync` answers, so guacd dropped the joiner after 15 seconds of silence.
const SILENT_DROP: &[u8] = include_bytes!("fixtures/guacd-1.6.0-vnc-join-silent-drop.guac");
const OBSERVED: &str = include_str!("fixtures/guacd-1.6.0-vnc-join-observed.json");

/// The owner's remote screen was 64 x 48.
const JOINER_DISPLAY: Display = Display {
    width: 800,
    height: 600,
    dpi: 96,
};
const CLIENT_TIMEOUT: u16 = 0x0308;
const JOINER_NAMES: [&str; 3] = ["viewer", "second", "third"];

fn instructions(fixture: &[u8]) -> Vec<Instruction> {
    let instructions = Decoder::new().feed(fixture).unwrap();
    let encoded: String = instructions.iter().map(encode).collect();
    assert_eq!(encoded.as_bytes(), fixture, "whole instructions only");
    instructions
}

fn single(fixture: &[u8]) -> Instruction {
    let mut instructions = instructions(fixture);
    assert_eq!(instructions.len(), 1, "one instruction per fixture");
    instructions.remove(0)
}

fn owner_id() -> String {
    let ready = single(READY);
    assert_eq!(ready.opcode, "ready");
    assert_eq!(ready.args.len(), 1);
    ready.args[0].clone()
}

fn join_params(read_only: &str) -> ConnectParams {
    let mut values = ArgValues::new();
    values.set("read-only", read_only);
    ConnectParams {
        display: JOINER_DISPLAY,
        timezone: "UTC".to_owned(),
        name: "viewer".to_owned(),
        audio: &[],
        values,
    }
}

fn observed() -> Value {
    serde_json::from_str(OBSERVED).unwrap()
}

fn is_senders_own(event: &Value, sender: &Value) -> bool {
    match event["event"].as_str() {
        Some("PointerEvent") => serde_json::json!([event["x"], event["y"]]) == sender["pointer"],
        Some("KeyEvent") => event["keysym"] == sender["keysym"],
        _ => false,
    }
}

#[test]
fn gw_014_the_handshake_joins_with_the_owners_id_and_is_ready_on_it() {
    let id = owner_id();
    let (mut handshake, select) = Handshake::new(&id, join_params("true"));
    assert_eq!(select, Instruction::new("select", [id.as_str()]));

    let args = single(JOIN_ARGS);
    let names = args.args[1..].to_vec();
    let Ok(HandshakeStep::Send(sent)) = handshake.on_instruction(args) else {
        panic!("the handshake answers the join's args");
    };
    let opcodes: Vec<&str> = sent.iter().map(|i| i.opcode.as_str()).collect();
    assert_eq!(
        opcodes,
        [
            "size", "audio", "video", "image", "timezone", "name", "connect"
        ]
    );
    assert_eq!(sent[0].args, ["800", "600", "96"]);
    assert!(sent[1].args.is_empty() && sent[2].args.is_empty());
    assert_eq!(sent[4].args, ["UTC"]);
    let connect = &sent[6].args;
    assert_eq!(connect.len(), names.len() + 1);
    for (name, value) in names.iter().zip(&connect[1..]) {
        let want = if name == "read-only" { "true" } else { "" };
        assert_eq!(value, want, "value of {name}");
    }

    let ready = instructions(OPENING).remove(0);
    assert_eq!(
        handshake.on_instruction(ready),
        Ok(HandshakeStep::Ready { connection_id: id })
    );
}

#[test]
fn ra_035_read_only_true_keeps_a_joiners_input_from_the_vnc_server() {
    let observed = observed();
    assert_eq!(observed["rfb_connections"], 1);
    assert_eq!(observed["rfb_client_init_shared"], serde_json::json!([1]));
    let senders = observed["input"].as_array().unwrap();
    assert!(senders.iter().any(|s| s["read_only"] == "true"));
    assert!(senders.iter().any(|s| s["read_only"] == ""));
    for sender in senders {
        let reached = sender["reached_vnc_server"].as_array().unwrap();
        let blocked = sender["read_only"] == "true";
        assert_eq!(reached.is_empty(), blocked, "{}", sender["connection"]);
        assert!(reached.iter().all(|event| is_senders_own(event, sender)));
        for kind in ["PointerEvent", "KeyEvent"] {
            assert_eq!(blocked, !reached.iter().any(|e| e["event"] == kind));
        }
    }
}

/// guacd leaves a dropped joiner's socket open, so the viewer relay closes it itself (RA-035).
#[test]
fn ra_035_guacd_drops_a_silent_joiner_and_leaves_its_socket_open() {
    let dropped = instructions(SILENT_DROP);
    let [error, disconnect] = dropped.as_slice() else {
        panic!("an error and a disconnect");
    };
    assert_eq!(error.opcode, "error");
    assert_eq!(error.args[1].parse::<u16>(), Ok(CLIENT_TIMEOUT));
    assert_eq!(
        *disconnect,
        Instruction::new("disconnect", Vec::<String>::new())
    );
    let observed = observed();
    let silent = observed["silent_joiners"].as_array().unwrap();
    assert_eq!(silent.len(), JOINER_NAMES.len());
    for joiner in silent {
        assert_eq!(joiner["silence_before_drop_s"], 15);
        assert_eq!(joiner["tcp_closed_before_recorder_exit"], false);
    }
}
