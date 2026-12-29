//! What a fake RFB server saw of joins to a live VNC connection through
//! `guacamole/guacd:1.6.0` (K4 Section 10, RA-035).

use serde_json::Value;

const OBSERVED: &str = include_str!("fixtures/guacd-1.6.0-vnc-join-observed.json");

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
