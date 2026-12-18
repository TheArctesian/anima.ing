use chrono::TimeZone as _;
use serde_json::json;

use agent_threads::drive::Private;

use super::*;

fn at(minute: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 9, 10, minute, 0)
        .single()
        .expect("a time")
}

fn initialized() -> Value {
    json!({"id": 1, "result": {"userAgent": "codex"}})
}

fn account(id: &str) -> Value {
    json!({"id": ACCOUNT_CALL, "result": {
        "account": {"email": "me@example.com", "planType": "pro"},
        "userId": id,
        "requiresOpenaiAuth": true,
    }})
}

fn limits() -> Value {
    json!({"id": LIMITS_CALL, "result": {"rateLimits": {
        "primary": {"usedPercent": 42.0, "windowDurationMins": 300, "resetsAt": 1_765_300_000},
        "secondary": null,
    }}})
}

/// The ends that a run of lines gives: none while the ask still reads.
fn hear(lines: &[Value]) -> Vec<Option<AccountFacts>> {
    let mut gathered = Gathered::default();
    let mut ends = Vec::new();
    for line in lines {
        match gathered.heard(line) {
            Heard::Done(facts) => ends.push(facts),
            Heard::Write(_) | Heard::Nothing => {}
        }
    }
    ends
}

#[test]
fn def_019_codex_is_asked_for_its_account_and_its_limits_after_initialize() {
    let mut gathered = Gathered::default();
    let Heard::Write(lines) = gathered.heard(&initialized()) else {
        panic!("the calls after initialize");
    };
    let methods: Vec<Value> = lines
        .iter()
        .map(|line| serde_json::from_str::<Value>(line).expect("JSON")["method"].clone())
        .collect();
    assert_eq!(
        methods,
        [
            json!("initialized"),
            json!("account/read"),
            json!("account/rateLimits/read")
        ]
    );
}

#[test]
fn def_019_an_ask_gives_the_identifier_the_plan_and_the_limits_in_either_order() {
    for lines in [
        [initialized(), account("user-1"), limits()],
        [initialized(), limits(), account("user-1")],
    ] {
        let facts = hear(&lines).pop().flatten().expect("facts");
        assert_eq!(facts.id.as_ref().map(Private::reveal), Some("user-1"));
        assert_eq!(facts.plan.as_deref(), Some("pro"));
        assert_eq!(facts.limits.len(), 1);
        assert_eq!(facts.limits[0].used_percent, Some(42));
    }
}

#[test]
fn def_019_an_error_answer_is_not_taken_for_a_sign_out() {
    let error = json!({"id": ACCOUNT_CALL, "error": {"code": -32600, "message": "no"}});
    let facts = hear(&[initialized(), error, limits()])
        .pop()
        .flatten()
        .expect("the limits");
    assert!(!facts.signed_out);
    assert!(facts.id.is_none());
    assert_eq!(facts.limits.len(), 1);
    let both = json!({"id": LIMITS_CALL, "error": {"code": -32600, "message": "no"}});
    let error = json!({"id": ACCOUNT_CALL, "error": {"code": -32600, "message": "no"}});
    assert_eq!(hear(&[initialized(), error, both]), [None]);
}

#[test]
fn def_019_a_signed_out_codex_gives_a_sign_out_with_no_limits() {
    let out = json!({"id": ACCOUNT_CALL, "result": {"account": null, "requiresOpenaiAuth": true}});
    let facts = hear(&[initialized(), limits(), out])
        .pop()
        .flatten()
        .expect("facts");
    assert!(facts.signed_out);
    assert_eq!(facts.limits.len(), 0);
}

#[test]
fn def_019_a_notice_or_an_unknown_answer_does_not_end_the_ask() {
    let notice = json!({"method": "account/rateLimits/updated", "params": {}});
    let other = json!({"id": 9, "result": {}});
    assert_eq!(hear(&[initialized(), notice, other, account("u")]), []);
}

#[test]
fn def_019_an_account_is_asked_only_when_neither_a_report_nor_an_ask_is_fresh() {
    let mut asks = Asks::default();
    let codex = (Program::Codex, None);
    assert!(asks.due(&codex, None, at(0)), "never reported");
    assert!(
        !asks.due(&codex, Some(at(0)), at(9)),
        "a thread reported it"
    );
    assert!(asks.due(&codex, Some(at(0)), at(10)));
    asks.start(&codex, at(10));
    assert!(!asks.due(&codex, None, at(30)), "an ask runs");
    asks.open.clear();
    assert!(!asks.due(&codex, None, at(19)), "the last ask is fresh");
    assert!(asks.due(&codex, None, at(20)));
    assert!(
        asks.due(&(Program::ClaudeCode, None), None, at(11)),
        "each program on its own"
    );
    assert!(
        asks.due(&(Program::Codex, Some("work".to_owned())), None, at(11)),
        "each account profile on its own (R-784)"
    );
}

/// The answer of Claude Code to `initialize`, with its account.
fn claude_initialized() -> Value {
    json!({"type": "control_response", "response": {
    "subtype": "success", "request_id": CLAUDE_CALL, "response": {
        "account": {"email": "Me@Example.com", "organization": "Org", "subscriptionType": "Claude Max"}
    }}})
}

/// The lines that the ask wrote to Claude Code and its end, for lines heard in order; it
/// panics when the lines do not end the ask.
fn hear_claude(lines: &[Value]) -> (Vec<String>, Option<AccountFacts>) {
    let mut account = None;
    let mut written = Vec::new();
    for line in lines {
        match claude_heard(&mut account, line) {
            Heard::Done(facts) => return (written, facts),
            Heard::Write(more) => written.extend(more),
            Heard::Nothing => {}
        }
    }
    panic!("the lines did not end the ask");
}

#[test]
fn r_claudeaccountkey_claude_code_gives_its_account_in_its_answer_to_initialize() {
    let init = json!({"type": "system", "subtype": "init", "session_id": "s"});
    let usage = json!({"type": "control_response", "response": {
        "subtype": "success", "request_id": CLAUDE_USAGE_CALL,
        "response": {"rate_limits_available": false}}});
    let (_, end) = hear_claude(&[init, claude_initialized(), usage]);
    let Some(facts) = end else {
        panic!("the account");
    };
    assert_eq!(
        facts.id.as_ref().map(Private::reveal),
        Some("me@example.com\nOrg")
    );
    assert_eq!(facts.plan.as_deref(), Some("Claude Max"));
}

#[test]
fn au_19_claude_code_is_asked_for_its_limits_after_initialize_and_gives_both() {
    let usage = json!({"type": "control_response", "response": {
    "subtype": "success", "request_id": CLAUDE_USAGE_CALL, "response": {
        "rate_limits_available": true,
        "rate_limits": {
            "five_hour": null,
            "seven_day": {"utilization": 7, "resets_at": "2026-12-23T12:00:00+00:00"},
        },
    }}});
    let (written, end) = hear_claude(&[claude_initialized(), usage]);
    let asked: Value = serde_json::from_str(&written[0]).expect("JSON");
    assert_eq!(asked["request"]["subtype"], "get_usage");
    let Some(facts) = end else {
        panic!("the account and its limits");
    };
    assert_eq!(facts.plan.as_deref(), Some("Claude Max"));
    let windows: Vec<(&str, Option<u8>)> = facts
        .limits
        .iter()
        .map(|limit| (limit.window.as_str(), limit.used_percent))
        .collect();
    assert_eq!(windows, [("seven_day", Some(7))]);
}

#[test]
fn au_19_a_claude_code_that_refuses_get_usage_gives_its_account_with_no_limits() {
    let refused = json!({"type": "control_response", "response": {
        "subtype": "error", "request_id": CLAUDE_USAGE_CALL, "error": "Unknown subtype"}});
    let (_, end) = hear_claude(&[claude_initialized(), refused]);
    let Some(facts) = end else {
        panic!("the account");
    };
    assert_eq!(facts.plan.as_deref(), Some("Claude Max"));
    assert_eq!(facts.limits.len(), 0);
}
