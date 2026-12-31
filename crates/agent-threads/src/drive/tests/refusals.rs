//! Which failed turn is a refusal of the sign-in by the vendor (THR-345).

use super::{claude::NOT_LOGGED_IN, *};

#[test]
fn thr_345_only_a_turn_that_the_vendor_refused_says_so() {
    let mut decoder = ClaudeDecoder::new();
    let mut read = |lines: &str| {
        for line in lines.lines() {
            decoder.read(line.as_bytes());
        }
        decoder.refused_sign_in()
    };
    assert!(read(NOT_LOGGED_IN));
    let limit = NOT_LOGGED_IN.replace("authentication_failed", "rate_limit");
    assert!(!read(&limit), "a limit is no fault of the sign-in");
    assert!(read(NOT_LOGGED_IN));
    let again = NOT_LOGGED_IN.replace(r#""is_error":true"#, r#""is_error":false"#);
    assert!(!read(&again), "the program signed in again within its turn");
}

/// From the schema of `codex app-server`; no refusal of a real account is recorded.
#[test]
fn thr_345_only_an_unauthorized_turn_of_codex_is_a_refused_sign_in() {
    for (status, info, refused) in [
        ("failed", r#""unauthorized""#, true),
        (
            "failed",
            r#"{"responseTooManyFailedAttempts":{"httpStatusCode":401}}"#,
            true,
        ),
        (
            "failed",
            r#"{"httpConnectionFailed":{"httpStatusCode":503}}"#,
            false,
        ),
        ("failed", r#""usageLimitExceeded""#, false),
        ("failed", "null", false),
        ("interrupted", r#""unauthorized""#, false),
    ] {
        let line = format!(
            r#"{{"method":"turn/completed","params":{{"threadId":"t","turn":{{"id":"u","items":[],"status":"{status}","error":{{"message":"m","codexErrorInfo":{info}}}}}}}}}"#
        );
        let mut decoder = CodexDecoder::new();
        decoder.read(line.as_bytes());
        assert_eq!(decoder.refused_sign_in(), refused, "{status} {info}");
    }
}
