//! The sign-in and the billing answer of Grok (AU-21, R-NEW-groklimits): the token is read from
//! the grok.com entry only and shows in no `Debug` or error; the answer gives one limit of the
//! plan, or none.

use chrono::{DateTime, TimeDelta, Utc};
use proptest::prelude::*;
use serde_json::json;

use super::MARKER;
use crate::agent_usage::grok_billing::plan_limit;
use crate::agent_usage::grok_sign_in::{GrokSignIn, SignInError};

fn now() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2026-12-17T12:00:00Z")
        .expect("a time")
        .with_timezone(&Utc)
}

/// A file with a grok.com sign-in whose token, refresh token and other sign-in hold [`MARKER`].
fn file(entry: &serde_json::Value) -> Vec<u8> {
    let token = format!("{MARKER}-other");
    serde_json::to_vec(&json!({
        "https://accounts.x.ai/sign-in": entry,
        "https://idp.example.com": { "key": token },
    }))
    .expect("serialises")
}

fn signed_in() -> serde_json::Value {
    json!({
        "key": MARKER,
        "refresh_token": format!("{MARKER}-refresh"),
        "user_id": "8c1e7a52-77d0-4b8e-9f43-5a1d2e3f4b6c",
        "email": "Person@Example.com",
        "expires_at": "2026-12-20T12:00:00Z",
    })
}

#[test]
fn au_21_the_token_and_the_account_come_from_the_grok_com_sign_in() {
    let sign_in = GrokSignIn::parse(&file(&signed_in()), now()).expect("a sign-in");
    assert_eq!(sign_in.token().reveal(), MARKER);
    assert_eq!(sign_in.identifier(), "8c1e7a52-77d0-4b8e-9f43-5a1d2e3f4b6c");
    assert_eq!(
        sign_in
            .address()
            .map(crate::agent_usage::account::Address::reveal),
        Some("Person@Example.com")
    );
}

#[test]
fn au_21_with_no_user_id_the_account_is_its_email_in_lower_case() {
    let mut entry = signed_in();
    entry["user_id"] = json!(null);
    let sign_in = GrokSignIn::parse(&file(&entry), now()).expect("a sign-in");
    assert_eq!(sign_in.identifier(), "person@example.com");
}

#[test]
fn au_21_a_sign_in_with_no_account_token_or_entry_gives_no_token() {
    let mut nameless = signed_in();
    nameless["user_id"] = json!(" ");
    nameless["email"] = json!(42);
    assert_eq!(
        GrokSignIn::parse(&file(&nameless), now()).err(),
        Some(SignInError::NoAccount),
        "never the token as the identifier"
    );
    for key in [
        json!(null),
        json!(""),
        json!("two words"),
        json!("a\nb"),
        json!(7),
    ] {
        let mut entry = signed_in();
        entry["key"] = key;
        let refused = GrokSignIn::parse(&file(&entry), now()).err();
        assert!(
            matches!(
                refused,
                Some(SignInError::NoToken | SignInError::Unreadable)
            ),
            "{refused:?}"
        );
    }
    let other = serde_json::to_vec(&json!({ "https://idp.example.com": { "key": MARKER } }))
        .expect("serialises");
    assert_eq!(
        GrokSignIn::parse(&other, now()).err(),
        Some(SignInError::NoSignIn),
        "the token of another sign-in is not used"
    );
    for garbage in [
        &b"not json"[..],
        b"[]",
        b"",
        b"{\"https://accounts.x.ai/sign-in\": 3}",
    ] {
        assert_eq!(
            GrokSignIn::parse(garbage, now()).err(),
            Some(SignInError::Unreadable)
        );
    }
}

#[test]
fn au_21_an_expired_token_is_not_sent() {
    for expired in [
        json!("2026-12-17T11:59:59Z"),
        json!(now().timestamp()),
        json!(now().timestamp_millis() - 1),
    ] {
        let mut entry = signed_in();
        entry["expires_at"] = expired;
        assert_eq!(
            GrokSignIn::parse(&file(&entry), now()).err(),
            Some(SignInError::Expired)
        );
    }
    let mut later = signed_in();
    later["expires_at"] = json!((now() + TimeDelta::hours(1)).timestamp());
    assert!(GrokSignIn::parse(&file(&later), now()).is_ok());
    let mut unknown = signed_in();
    unknown["expires_at"] = json!({ "when": "soon" });
    assert!(
        GrokSignIn::parse(&file(&unknown), now()).is_ok(),
        "an expiry of another form leaves the refusal to Grok"
    );
}

#[test]
fn au_21_the_token_is_in_no_debug_and_no_error() {
    let sign_in = GrokSignIn::parse(&file(&signed_in()), now()).expect("a sign-in");
    let shown = format!("{sign_in:?} {:?}", sign_in.token());
    assert!(!shown.contains(MARKER), "{shown}");
    assert!(!shown.contains("8c1e7a52"), "nor the identifier: {shown}");
    let mut wrong = signed_in();
    wrong["user_id"] = json!(MARKER);
    wrong["key"] = json!(format!("{MARKER} with a space"));
    let truncated = &file(&signed_in())[..40];
    for bytes in [file(&wrong), truncated.to_vec()] {
        let error = GrokSignIn::parse(&bytes, now()).expect_err("refused");
        let shown = format!("{error} {error:?}");
        assert!(!shown.contains(MARKER), "{shown}");
    }
}

#[test]
fn au_21_a_weekly_or_monthly_period_is_one_limit_that_resets_at_its_end() {
    let answer = |kind: &str, used: serde_json::Value| {
        serde_json::to_vec(&json!({ "config": {
            "creditUsagePercent": used,
            "currentPeriod": { "type": kind, "start": "2026-12-14T00:00:00Z", "end": "2026-12-21T00:00:00Z" },
            "other": MARKER,
        }}))
        .expect("serialises")
    };
    let weekly = plan_limit(&answer("USAGE_PERIOD_TYPE_WEEKLY", json!(41.6))).expect("a limit");
    assert_eq!(weekly.window, "weekly");
    assert_eq!(weekly.used_percent, Some(42));
    assert_eq!(
        weekly.resets_at.map(|at| at.to_rfc3339()),
        Some("2026-12-21T00:00:00+00:00".to_owned())
    );
    assert!(!weekly.reached);
    let monthly = plan_limit(&answer("USAGE_PERIOD_TYPE_MONTHLY", json!(250))).expect("a limit");
    assert_eq!(
        (monthly.window.as_str(), monthly.used_percent),
        ("monthly", Some(100)),
        "a share out of range is held at the end"
    );
    let other = plan_limit(&answer("USAGE_PERIOD_TYPE_DAILY", json!(-3))).expect("a limit");
    assert_eq!(
        (other.window.as_str(), other.used_percent),
        ("subscription", Some(0))
    );
    assert!(crate::agent_usage::account::is_window(&other.window));
}

#[test]
fn au_21_a_missing_share_is_0_only_for_a_dated_weekly_or_monthly_period() {
    let answer = |kind: &str, start: &str| {
        serde_json::to_vec(&json!({ "config": {
            "currentPeriod": { "type": kind, "start": start, "end": "2026-12-21T00:00:00Z" },
        }}))
        .expect("serialises")
    };
    let dated = plan_limit(&answer("USAGE_PERIOD_TYPE_WEEKLY", "2026-12-14T00:00:00Z"));
    assert_eq!(dated.map(|limit| limit.used_percent), Some(Some(0)));
    assert_eq!(
        plan_limit(&answer("USAGE_PERIOD_TYPE_WEEKLY", "2026-12-22T00:00:00Z")),
        None,
        "a start after the end"
    );
    assert_eq!(
        plan_limit(&answer("USAGE_PERIOD_TYPE_OTHER", "2026-12-14T00:00:00Z")),
        None
    );
}

#[test]
fn au_21_an_answer_of_another_form_gives_no_limit() {
    for body in [
        &b"<html>502</html>"[..],
        b"",
        b"{}",
        b"{\"config\":null}",
        b"{\"config\":{\"creditUsagePercent\":\"12\"}}",
        b"{\"config\":{\"creditUsagePercent\":1e400}}",
        b"{\"config\":{\"currentPeriod\":{\"type\":7}}}",
    ] {
        assert_eq!(plan_limit(body), None, "{}", String::from_utf8_lossy(body));
    }
}

proptest! {
    #[test]
    fn au_21_no_bytes_make_the_parsers_panic(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
        let _ = GrokSignIn::parse(&bytes, now());
        let _ = plan_limit(&bytes);
    }

    #[test]
    fn au_21_any_share_of_a_weekly_period_is_a_percent(used in proptest::num::f64::ANY) {
        let body = format!(
            r#"{{"config":{{"creditUsagePercent":{used:?},"currentPeriod":{{"type":"USAGE_PERIOD_TYPE_WEEKLY"}}}}}}"#
        );
        if let Some(limit) = plan_limit(body.as_bytes()) {
            prop_assert!(limit.used_percent.is_some_and(|share| share <= 100));
        }
    }
}
