use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

use super::{
    FromHub, FromRunner, Malformed, decode_from_hub, decode_from_runner, from_hub::SignInForm,
};

const ACCOUNT: &str = "0190a000-0000-7000-8000-00000000acc0";
pub(super) const RUN: &str = "0193d1d8-0000-7000-8000-000000000001";
const SIGN_IN: &[u8] = br#"{"tokens":{"refresh":"very-secret-refresh"}}"#;

pub(super) fn bytes(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).expect("json")
}

pub(super) fn start() -> Value {
    json!({
        "type": "start", "run": RUN, "program": "codex", "kind": "bot_run", "parent": null,
        "access": "full", "prompt": "the instructions of the bot",
        "workspace": {"repository": "https://github.com/o/r.git", "base": "main", "branch": "bot/triage/1"},
        "git": {"token": "ghs_secretgittoken", "expiresAt": "2026-12-08T13:00:00Z"},
        "signIn": {"account": ACCOUNT, "copy": 7, "form": "login_file", "bytes": STANDARD.encode(SIGN_IN)},
        "limits": {"seconds": 14400}
    })
}

fn ready() -> Value {
    json!({
        "type": "ready", "protocol": 4, "runnerVersion": "0.9.3",
        "catalogue": [{"program": "claude_code", "version": "2.3.1"}],
        "installed": [], "slots": 2,
        "limits": {"memoryMib": 2048, "processors": 1.0, "hostMemoryMib": 7820, "hostProcessors": 4, "freeDiskMib": 18000},
        "egress": "restricted",
        "runs": [{"run": RUN, "state": "running", "lastSequence": 41}]
    })
}

pub(super) fn with(mut value: Value, member: &str, new: Value) -> Value {
    value[member] = new;
    value
}

#[test]
fn k12_5_4_a_start_parses_with_its_secrets() {
    let Ok(FromHub::Start(start)) = decode_from_hub(&bytes(&start())) else {
        panic!("a start");
    };
    assert_eq!(start.sign_in.bytes.expose(), SIGN_IN);
    assert_eq!(start.git.expect("git").token.expose(), "ghs_secretgittoken");
    assert_eq!(start.sign_in.copy, 7);
}

#[test]
fn k12_5_a_message_survives_its_own_encoding() {
    let message = decode_from_hub(&bytes(&start())).expect("a start");
    let again = decode_from_hub(&message.encode().expect("encoded")).expect("parsed again");
    let FromHub::Start(again) = again else {
        panic!("a start");
    };
    assert_eq!(again.sign_in.bytes.expose(), SIGN_IN);
    let ready = decode_from_runner(&bytes(&ready())).expect("a ready");
    let FromRunner::Ready(parsed) =
        decode_from_runner(&ready.encode().expect("encoded")).expect("again")
    else {
        panic!("a ready");
    };
    assert_eq!(parsed.slots, 2);
}

#[test]
fn log_007_the_debug_of_a_message_holds_its_type_and_run_only() {
    let message = decode_from_hub(&bytes(&start())).expect("a start");
    let shown = format!("{message:?}");
    assert!(shown.contains("start") && shown.contains(RUN));
    for secret in ["ghs_secretgittoken", "very-secret-refresh", "instructions"] {
        assert!(!shown.contains(secret), "{secret} in {shown}");
    }
}

#[test]
fn k12_4_3_an_unknown_type_or_a_frame_that_is_not_one_object_is_refused() {
    assert_eq!(
        decode_from_hub(br#"{"type":"shell","command":"id"}"#).err(),
        Some(Malformed::UnknownType)
    );
    assert_eq!(
        decode_from_runner(br#"{"type":"start"}"#).err(),
        Some(Malformed::UnknownType),
        "a type of the other direction is unknown here"
    );
    for frame in [
        &b"[]"[..],
        b"{}",
        b"\"ping\"",
        b"{\"type\":1}",
        b"{\"type\":\"ping\"} {}",
        b"\xff",
    ] {
        assert_eq!(decode_from_hub(frame).err(), Some(Malformed::NotAnObject));
    }
}

#[test]
fn k12_4_3_a_duplicate_member_is_refused() {
    let doubled = br#"{"type":"stop","run":"0193d1d8-0000-7000-8000-000000000001","run":"0193d1d8-0000-7000-8000-000000000002","reason":"operator"}"#;
    assert_eq!(decode_from_hub(doubled).err(), Some(Malformed::Value));
    let doubled_type = br#"{"type":"ping","type":"start"}"#;
    assert_eq!(
        decode_from_hub(doubled_type).err(),
        Some(Malformed::NotAnObject)
    );
}

#[test]
fn k12_4_3_unknown_members_of_a_known_type_are_ignored() {
    let frame = br#"{"type":"stop","run":"0193d1d8-0000-7000-8000-000000000001","reason":"update","later":{"x":1}}"#;
    assert!(matches!(decode_from_hub(frame), Ok(FromHub::Stop(_))));
}

#[test]
fn k12_5_each_type_has_its_own_limit() {
    let padded = json!({"type": "ping", "pad": "x".repeat(64)});
    assert_eq!(
        decode_from_hub(&bytes(&padded)).err(),
        Some(Malformed::TooLarge)
    );
    let stop = json!({"type": "stop", "run": RUN, "reason": "operator", "pad": "x".repeat(1024)});
    assert_eq!(
        decode_from_hub(&bytes(&stop)).err(),
        Some(Malformed::TooLarge)
    );
    let prompt = with(start(), "prompt", json!("p".repeat(256 * 1024 + 1)));
    assert!(decode_from_hub(&bytes(&prompt)).is_err());
}

#[test]
fn k12_4_3_a_wrong_base64_is_refused() {
    let mut frame = start();
    frame["signIn"]["bytes"] = json!("not*base64");
    assert_eq!(
        decode_from_hub(&bytes(&frame)).err(),
        Some(Malformed::Value)
    );
    let short = json!({"type": "hello", "protocol": 4, "challenge": STANDARD.encode([1; 31])});
    assert_eq!(
        decode_from_hub(&bytes(&short)).err(),
        Some(Malformed::Value)
    );
    let empty = with(
        start(),
        "signIn",
        json!({"account": ACCOUNT, "copy": 1, "form": "login_file", "bytes": ""}),
    );
    assert_eq!(
        decode_from_hub(&bytes(&empty)).err(),
        Some(Malformed::Value)
    );
}

#[test]
fn k12_4_3_a_value_out_of_range_is_refused() {
    let many_slots = with(ready(), "slots", json!(65));
    assert_eq!(
        decode_from_runner(&bytes(&many_slots)).err(),
        Some(Malformed::Value)
    );
    let negative = with(ready(), "slots", json!(-1));
    assert_eq!(
        decode_from_runner(&bytes(&negative)).err(),
        Some(Malformed::Value)
    );
    let mut nan = ready();
    nan["limits"]["processors"] = json!(1e300);
    assert_eq!(
        decode_from_runner(&bytes(&nan)).err(),
        Some(Malformed::Value)
    );
    let doubled_run = with(
        ready(),
        "runs",
        json!([
            {"run": RUN, "state": "running", "lastSequence": 1},
            {"run": RUN, "state": "running", "lastSequence": 2}
        ]),
    );
    assert_eq!(
        decode_from_runner(&bytes(&doubled_run)).err(),
        Some(Malformed::Value)
    );
    let zero_copy = with(
        start(),
        "signIn",
        json!({"account": ACCOUNT, "copy": 0, "form": "login_file", "bytes": STANDARD.encode(SIGN_IN)}),
    );
    assert_eq!(
        decode_from_hub(&bytes(&zero_copy)).err(),
        Some(Malformed::Value)
    );
    let no_time = with(start(), "limits", json!({"seconds": 0}));
    assert_eq!(
        decode_from_hub(&bytes(&no_time)).err(),
        Some(Malformed::Value)
    );
}

#[test]
fn k12_5_4_a_worker_names_its_parent_and_no_other_run_does() {
    let orphan_worker = with(start(), "kind", json!("worker"));
    assert_eq!(
        decode_from_hub(&bytes(&orphan_worker)).err(),
        Some(Malformed::Value)
    );
    let bot_with_parent = with(start(), "parent", json!(RUN));
    assert_eq!(
        decode_from_hub(&bytes(&bot_with_parent)).err(),
        Some(Malformed::Value)
    );
    let worker = with(with(start(), "kind", json!("worker")), "parent", json!(RUN));
    assert!(decode_from_hub(&bytes(&worker)).is_ok());
}

#[test]
fn k12_5_4_the_repository_is_https_and_the_branches_are_plain() {
    for repository in [
        "http://github.com/o/r",
        "https://user:pw@github.com/o/r",
        "https://",
        "https://a b",
        "ssh://git@x/r",
    ] {
        let mut frame = start();
        frame["workspace"]["repository"] = json!(repository);
        assert_eq!(
            decode_from_hub(&bytes(&frame)).err(),
            Some(Malformed::Value),
            "{repository}"
        );
    }
    let mut option = start();
    option["workspace"]["branch"] = json!("--upload-pack=x");
    assert_eq!(
        decode_from_hub(&bytes(&option)).err(),
        Some(Malformed::Value)
    );
}

#[test]
fn k12_5_2_events_hold_one_to_twelve_entries_of_at_most_32_kib() {
    let events = |entries: Vec<Value>| json!({"type": "events", "run": RUN, "sequence": 3, "summary": {}, "entries": entries});
    assert!(decode_from_runner(&bytes(&events(vec![json!({"a": 1})]))).is_ok());
    assert_eq!(
        decode_from_runner(&bytes(&events(vec![]))).err(),
        Some(Malformed::Value)
    );
    assert_eq!(
        decode_from_runner(&bytes(&events(vec![json!(1); 13]))).err(),
        Some(Malformed::Value)
    );
    assert_eq!(
        decode_from_runner(&bytes(&events(vec![json!("x".repeat(33 * 1024))]))).err(),
        Some(Malformed::Value)
    );
}

#[test]
fn log_007_a_malformed_frame_names_no_byte_of_it() {
    let mut frame = start();
    frame["limits"] = json!({"seconds": "ghs_secretgittoken"});
    let error = decode_from_hub(&bytes(&frame)).expect_err("refused");
    assert!(!format!("{error} {error:?}").contains("ghs_"));
}

#[test]
fn th231_only_supervised_git_sessions_can_keep_a_workspace() {
    let mut value = start();
    value["workspace"]["saved"] = json!({"account": RUN, "repository": RUN});
    assert!(decode_from_hub(&bytes(&value)).is_err());
    value["kind"] = json!("session");
    assert!(decode_from_hub(&bytes(&value)).is_err());
    value["access"] = json!("ask");
    let message = decode_from_hub(&bytes(&value)).expect("supervised session");
    let encoded = message.encode().expect("encoded");
    assert!(decode_from_hub(&encoded).is_ok());
    for kind in ["bot_run", "worker"] {
        assert!(decode_from_hub(&bytes(&with(value.clone(), "kind", json!(kind)))).is_err());
    }
    assert!(decode_from_hub(&bytes(&with(value.clone(), "git", Value::Null))).is_err());
    value["workspace"]["saved"]["account"] = json!(uuid::Uuid::nil());
    assert!(decode_from_hub(&bytes(&value)).is_err());
}

#[test]
fn th231_old_runners_do_not_offer_saved_workspaces() {
    for enabled in [false, true] {
        let mut frame = ready();
        if enabled {
            frame["persistentWorkspaces"] = json!(true);
        }
        let Ok(FromRunner::Ready(parsed)) = decode_from_runner(&bytes(&frame)) else {
            panic!("ready");
        };
        assert_eq!(parsed.persistent_workspaces, enabled);
    }
}

#[test]
fn thr_344_the_form_of_a_sign_in_is_required_and_known() {
    let mut frame = start();
    frame["signIn"]["form"] = json!("api_key");
    let Ok(FromHub::Start(start)) = decode_from_hub(&bytes(&frame)) else {
        panic!("a start");
    };
    assert_eq!(start.sign_in.form, SignInForm::ApiKey);
    frame["signIn"]["form"] = json!("password");
    assert!(decode_from_hub(&bytes(&frame)).is_err());
    frame["signIn"]
        .as_object_mut()
        .expect("an object")
        .remove("form");
    assert!(decode_from_hub(&bytes(&frame)).is_err());
}
