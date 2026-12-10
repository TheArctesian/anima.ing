//! The `command` frame (K12 Section 7.4): the kind `git` is typed and its token is wiped; each
//! other kind stays a value of the run's own checks; any bytes give an answer and no panic.

use proptest::prelude::*;
use serde_json::{Value, json};

use super::{FromHub, Malformed, decode_from_hub, from_hub::Payload};

const RUN: &str = "0193d1d8-0000-7000-8000-000000000001";
const ID: &str = "0193d1d8-0000-7000-8000-0000000000c1";

fn command(payload: &Value) -> Vec<u8> {
    serde_json::to_vec(&json!({"type": "command", "run": RUN, "id": ID, "payload": payload}))
        .expect("json")
}

fn payload(frame: &[u8]) -> Result<Payload, Malformed> {
    match decode_from_hub(frame)? {
        FromHub::Command(command) => Ok(command.payload),
        _ => Err(Malformed::UnknownType),
    }
}

#[test]
fn k12_7_4_a_git_command_holds_its_token_typed_and_writes_it_again() {
    let git = json!({"expiresAt": "2026-12-09T13:00:00Z", "token": "ghs_renewed", "kind": "git"});
    let Ok(Payload::Git(read)) = payload(&command(&git)) else {
        panic!("a git payload");
    };
    assert_eq!(read.token.expose(), "ghs_renewed");
    let Ok(FromHub::Command(decoded)) = decode_from_hub(&command(&git)) else {
        panic!("a command");
    };
    let written: Value =
        serde_json::from_slice(&FromHub::Command(decoded).encode().expect("encoded"))
            .expect("json");
    assert_eq!(written["payload"], git);
}

#[test]
fn k12_7_4_a_git_command_with_a_bad_token_is_malformed_and_others_stay_values() {
    let bad =
        json!({"kind": "git", "token": "ghs\nhost=evil", "expiresAt": "2026-12-09T13:00:00Z"});
    assert_eq!(payload(&command(&bad)).err(), Some(Malformed::Value));
    let missing = json!({"kind": "git", "expiresAt": "2026-12-09T13:00:00Z"});
    assert_eq!(payload(&command(&missing)).err(), Some(Malformed::Value));
    for other in [
        json!({"kind": "prompt", "text": "hi"}),
        json!({"kind": 7}),
        json!({"action": "stop"}),
    ] {
        assert!(
            matches!(payload(&command(&other)), Ok(Payload::Other(_))),
            "{other}"
        );
    }
}

proptest! {
    #[test]
    fn k12_4_3_any_bytes_after_a_command_type_give_an_answer_and_no_panic(
        tail in proptest::collection::vec(any::<u8>(), 0..256),
    ) {
        let mut frame = br#"{"type":"command","run":"0193d1d8-0000-7000-8000-000000000001","payload":{"kind":"git","token":"#.to_vec();
        frame.extend_from_slice(&tail);
        let _ = decode_from_hub(&frame);
    }
}
