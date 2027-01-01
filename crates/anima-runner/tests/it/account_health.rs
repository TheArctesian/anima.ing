//! THR-345 and THR-347 (TH256): what the end of a run says of its sign-in, and a test of an account,
//! which leaves no word of the program. The program is a script that plays Claude Code.

use serde_json::{Value, json};

use crate::{
    drive::{install, until_ended},
    given::{self, RESTRICTED, RUN},
};

/// What Claude Code 2.1.311 says with no sign-in that it can read (TH99).
const NOT_LOGGED_IN: &str = r#"echo '{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"Not logged in"}]},"session_id":"s","error":"authentication_failed"}'
echo '{"type":"result","subtype":"success","is_error":true,"result":"Not logged in","terminal_reason":"api_error","session_id":"s"}'"#;

/// Asks for a command, and says OK only when the answer is a refusal.
const ASKS: &str = r#"echo '{"type":"control_request","request_id":"r","request":{"subtype":"can_use_tool","tool_name":"Bash","input":{"command":"id"},"tool_use_id":"t"}}'
read -r answer
case "$answer" in *'"deny"'*) ;; *) exit 1 ;; esac
echo '{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"OK"}]},"session_id":"s"}'
echo '{"type":"result","subtype":"success","is_error":false,"result":"OK","session_id":"s"}'"#;

fn check() -> Value {
    let mut start = given::start(RUN);
    start["program"] = json!("claude_code");
    start["kind"] = json!("check");
    start["access"] = json!("ask");
    start["workspace"] = Value::Null;
    start["git"] = Value::Null;
    start["limits"] = json!({"seconds": 90});
    start
}

/// The number of batches of events, the outcome and the cause of `start` with the program `says`.
async fn ended(says: &str, start: Value) -> (usize, String, Option<String>) {
    given::clear_inheritable();
    let programs = tempfile::tempdir().expect("a folder");
    let script = format!("#!/bin/sh\nread -r first\nread -r second\n{says}\n");
    let catalogue = install(programs.path(), &script, None);
    let mut runner = given::runner_with(
        |mut parts| {
            parts.programs = programs.path().to_path_buf();
            given::vendor(catalogue)(parts)
        },
        RESTRICTED,
    );
    runner.next().await;
    runner.send(&start).await;
    let (events, outcome, cause) = until_ended(&mut runner).await;
    (events.len(), outcome, cause)
}

#[tokio::test]
async fn thr_345_a_refused_sign_in_ends_a_run_and_a_test_with_its_cause() {
    let mut bot = given::start(RUN);
    bot["program"] = json!("claude_code");
    let refused = Some("sign_in_refused".to_owned());
    let (events, outcome, cause) = ended(NOT_LOGGED_IN, bot).await;
    assert_eq!((outcome.as_str(), &cause), ("failed", &refused));
    assert!(
        events > 0,
        "the thread of a bot keeps what the program said"
    );
    let (events, outcome, cause) = ended(NOT_LOGGED_IN, check()).await;
    assert_eq!((events, outcome.as_str(), cause), (0, "failed", refused));
}

#[tokio::test]
async fn thr_347_a_test_refuses_each_request_and_nothing_that_was_said_leaves_the_runner() {
    let ended = ended(ASKS, check()).await;
    assert_eq!(ended, (0, "succeeded".to_owned(), None));
}

#[tokio::test]
async fn thr_345_a_session_ends_when_the_vendor_refuses_its_sign_in() {
    let mut session = check();
    session["kind"] = json!("session");
    let (_, outcome, cause) = ended(NOT_LOGGED_IN, session).await;
    assert_eq!(
        (outcome.as_str(), cause.as_deref()),
        ("failed", Some("sign_in_refused"))
    );
}
