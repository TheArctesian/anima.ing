//! The interactive path needs a real terminal; `ssh` runs here with standard input from a pipe.

mod files;
mod list;
mod terminal;

use serde_json::{Value, json};

use crate::kit::fake_hub::data;
use crate::kit::tunnel_hub::{FILES_TICKET, TERMINAL_TICKET};

pub const LOGIN_TOKEN: &str = "login-token-for-session-tests";
pub const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";
pub const SESSION: &str = "0190a000-0000-7000-8009-000000000001";

pub fn session(reason: Option<&str>) -> Value {
    json!({
        "id": SESSION, "deviceId": DEVICE, "deviceName": "web-1", "protocol": "SSH",
        "operatorName": "operator", "startedAt": "2026-11-13T09:00:00Z",
        "endedAt": reason.map(|_| "2026-11-13T09:05:00Z"), "endReason": reason,
        "clientAddr": "10.10.0.5",
    })
}

pub fn started(wake_sent: bool) -> Value {
    let wake = wake_sent.then(|| json!({ "relayName": "pi-home", "route": "SITE_RELAY" }));
    data(json!({ "startSession": {
        "sessionId": SESSION, "token": TERMINAL_TICKET, "tunnelPath": "/terminal",
        "wakeSent": wake_sent, "wake": wake, "wakeNotSent": null,
    }}))
}

pub fn files_opened() -> Value {
    data(json!({ "openFiles": { "token": FILES_TICKET, "tunnelPath": "/files" } }))
}

pub fn ended(reason: &str) -> Value {
    data(json!({ "endSession": session(Some(reason)) }))
}
