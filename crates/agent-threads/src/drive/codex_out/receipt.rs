//! Fields the runner needs from a Codex reply.

use serde_json::Value;

use super::side_chat;
use crate::drive::{DriveEvent, request::ProgramRequestId, text_of};
use crate::held;

/// Keep identity and side-chat policy evidence. Of an error keep its code and message: the answer to `initialize` names the home folder, and the
/// account facts of `account/read` go only into [`DriveEvent::Account`] (THR-051).
pub(super) fn reply(id: ProgramRequestId, value: &Value) -> DriveEvent {
    let ok = value.get("error").is_none();
    let result = if ok {
        let mut kept = serde_json::Map::new();
        for key in ["thread", "turn"] {
            if let Some(given) = value["result"][key]["id"].as_str() {
                kept.insert(key.to_owned(), serde_json::json!({"id": given}));
            }
        }
        if let Some((version, _)) = value["result"]["userAgent"]
            .as_str()
            .and_then(|agent| {
                agent
                    .strip_prefix("Codex Desktop/")
                    .or_else(|| agent.strip_prefix("anima/"))
            })
            .and_then(|agent| agent.split_once(' '))
            && !version.is_empty()
            && version.len() <= 32
            && version
                .bytes()
                .all(|byte| byte.is_ascii_digit() || byte == b'.')
        {
            kept.insert("animaInitializeVersion".to_owned(), Value::from(version));
        }
        side_chat::keep_receipt(&mut kept, &value["result"]);
        Value::Object(kept)
    } else {
        serde_json::json!({
            "code": value["error"]["code"],
            "message": held(&text_of(&value["error"]["message"]), 1024),
        })
    };
    DriveEvent::Reply { id, ok, result }
}
