//! The control of a session by a person (TH210, R-780; K12 Sections 7.3 and 7.4, K10
//! Section 6.5 C and D): the offer, and the checks of a prompt, an answer and a stop before a
//! line goes to the program. The payload parser takes any JSON from the network without a panic.

use agent_threads::drive::{
    DriveEvent, ProgramRequestId, Question, Request, RequestKind, TurnOutcome,
};
use anima_runner_channel::message::Program;
use proptest::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use super::control::{Applied, Control, OPEN_MOST, PROMPT_MOST};

const PROCESS: Uuid = Uuid::from_u128(0x0190_c000_0000_7000_8000_0000_0000_0210);

fn ended() -> DriveEvent {
    DriveEvent::TurnEnded {
        outcome: TurnOutcome::Completed,
        source_turn: None,
        detail: None,
        refused: 0,
    }
}

fn command_request() -> Request {
    Request {
        id: ProgramRequestId::Text("req-1".to_owned()),
        kind: RequestKind::Command,
        tool: "Bash".to_owned(),
        subject: "cargo test".to_owned(),
        diff: None,
        input: json!({"command": "cargo test"}),
        session_rules: vec!["cargo test *".to_owned()],
        offered: vec![json!({"toolName": "Bash", "ruleContent": "cargo test *"})],
        questions: Vec::new(),
    }
}

fn prompt(text: &str) -> Value {
    json!({"kind": "prompt", "prompt": text})
}

fn refused(applied: &Applied) -> Option<&'static str> {
    assert!(applied.lines.is_empty(), "a refused command writes nothing");
    applied.result.expect_err("refused")
}

#[test]
fn th210_a_session_takes_a_prompt_only_between_turns() {
    let mut control = Control::new(Program::ClaudeCode, PROCESS);
    let first = control.changed().expect("the first offer");
    assert_eq!(first["revision"], 1);
    assert_eq!(first["process"], PROCESS.to_string());
    assert_eq!(first["actions"], json!(["stop"]), "the first turn runs");
    assert_eq!(
        refused(&control.command(prompt("next"))),
        Some("busy"),
        "K10 6.5 C: a prompt while a turn runs"
    );
    control.heard(&ended());
    let idle = control.changed().expect("a changed offer");
    assert_eq!(idle["revision"], 2);
    assert_eq!(idle["actions"], json!(["stop", "prompt"]));
    let applied = control.command(prompt("the second prompt"));
    assert_eq!(applied.result, Ok(()));
    assert!(applied.lines[0].contains("the second prompt"));
    assert_eq!(
        control.changed().expect("busy again")["actions"],
        json!(["stop"])
    );
    assert_eq!(control.changed(), None, "no change, no new revision");
    assert_eq!(control.current().expect("the last offer")["revision"], 3);
}

#[test]
fn th210_codex_needs_its_thread_and_a_stop_names_the_live_turn() {
    let mut control = Control::new(Program::Codex, PROCESS);
    control.heard(&ended());
    assert_eq!(
        refused(&control.command(prompt("p"))),
        Some("busy"),
        "no thread of Codex yet"
    );
    control.heard(&DriveEvent::Session {
        id: "thread-9".to_owned(),
        model: None,
        mode: None,
    });
    let applied = control.command(prompt("next"));
    assert!(applied.lines[0].contains("turn/start") && applied.lines[0].contains("thread-9"));
    control.heard(&DriveEvent::TurnStarted {
        turn: Some("turn-2".to_owned()),
    });
    let offer = control.changed().expect("an offer");
    assert_eq!(
        offer["stopTargets"],
        json!([{"kind": "end", "process": PROCESS.to_string()},
            {"kind": "interrupt", "process": PROCESS.to_string(), "turn": "turn-2"}])
    );
    let interrupt = |turn: &str| json!({"kind": "stop", "target": {"kind": "interrupt", "process": PROCESS.to_string(), "turn": turn}});
    assert_eq!(
        refused(&control.command(interrupt("turn-1"))),
        Some("target_stale")
    );
    let applied = control.command(interrupt("turn-2"));
    assert!(applied.lines[0].contains("turn/interrupt") && !applied.end);
    let other = json!({"kind": "stop", "target": {"kind": "end", "process": "another"}});
    assert_eq!(refused(&control.command(other)), Some("target_stale"));
    let end = json!({"kind": "stop", "target": {"kind": "end", "process": PROCESS.to_string()}});
    let applied = control.command(end);
    assert_eq!((applied.result, applied.end), (Ok(()), true));
}

#[test]
fn th210_only_an_answer_of_a_person_to_the_live_request_reaches_the_program() {
    let mut control = Control::new(Program::ClaudeCode, PROCESS);
    control.heard(&DriveEvent::Request(command_request()));
    let offer = control.changed().expect("an offer");
    assert_eq!(offer["actions"], json!(["stop", "answer"]));
    let request = &offer["requests"][0];
    assert_eq!(
        (&request["kind"], &request["id"], &request["details"]),
        (&json!("approval"), &json!("r1"), &json!("cargo test"))
    );
    assert_eq!(
        request["decisions"],
        json!(["allow_once", "decline", "allow_session"])
    );
    assert_eq!(request["rules"][0]["selector"], "s0");
    let revision = offer["revision"].as_i64().expect("a revision");
    let answer = |request: &str, revision: i64, decision: Value| {
        json!({"kind": "answer", "process": PROCESS.to_string(), "revision": revision,
            "request": request, "answer": decision})
    };
    let once = json!({"kind": "approval", "decision": "allow_once"});
    assert_eq!(
        refused(&control.command(answer("r1", revision + 1, once.clone()))),
        Some("target_stale")
    );
    assert_eq!(
        refused(&control.command(answer("r9", revision, once.clone()))),
        Some("request_unknown")
    );
    let rule = json!({"kind": "approval", "decision": "allow_session", "selector": "s4"});
    assert_eq!(
        refused(&control.command(answer("r1", revision, rule))),
        Some("invalid_answer")
    );
    let question = json!({"kind": "question", "answers": []});
    assert_eq!(
        refused(&control.command(answer("r1", revision, question))),
        Some("invalid_answer")
    );
    let session = json!({"kind": "approval", "decision": "allow_session", "selector": "s0"});
    let applied = control.command(answer("r1", revision, session));
    assert_eq!(applied.result, Ok(()));
    assert!(
        applied.lines[0].contains("cargo test *"),
        "the rule that the program offered"
    );
    assert_eq!(
        refused(&control.command(answer("r1", revision, once))),
        Some("request_resolved")
    );
    assert_eq!(control.changed().expect("answered")["requests"], json!([]));
    control.heard(&DriveEvent::RequestClosed {
        id: ProgramRequestId::Text("req-1".to_owned()),
    });
    control.heard(&ended());
    assert_eq!(
        control.changed().expect("idle")["actions"],
        json!(["stop", "prompt"])
    );
}

#[test]
fn th210_an_answer_to_only_some_questions_does_not_reach_the_program() {
    let mut control = Control::new(Program::ClaudeCode, PROCESS);
    let question = |key: &str| Question {
        key: key.to_owned(),
        header: None,
        text: key.to_owned(),
        choices: vec!["Yes".to_owned(), "No".to_owned()],
        many: false,
    };
    control.heard(&DriveEvent::Request(Request {
        kind: RequestKind::Question,
        questions: vec![question("first"), question("second")],
        ..command_request()
    }));
    let revision = control.changed().expect("an offer")["revision"].clone();
    let answer = |keys: &[&str]| {
        let answers: Vec<Value> = keys
            .iter()
            .map(|key| json!({"key": key, "values": [{"kind": "choice", "id": "c0"}]}))
            .collect();
        json!({"kind": "answer", "process": PROCESS.to_string(), "revision": revision,
            "request": "r1", "answer": {"kind": "question", "answers": answers}})
    };
    assert_eq!(
        refused(&control.command(answer(&["first"]))),
        Some("invalid_answer")
    );
    assert_eq!(control.command(answer(&["first", "second"])).result, Ok(()));
}

#[test]
fn th210_a_prompt_out_of_its_bounds_or_an_unknown_member_is_refused_with_no_cause() {
    let mut control = Control::new(Program::ClaudeCode, PROCESS);
    control.heard(&ended());
    assert_eq!(refused(&control.command(prompt("   "))), None);
    assert_eq!(
        refused(&control.command(prompt(&"x".repeat(PROMPT_MOST + 1)))),
        None
    );
    let extra = json!({"kind": "prompt", "prompt": "p", "admin": true});
    assert_eq!(refused(&control.command(extra)), None);
    assert_eq!(
        refused(&control.command(json!({"kind": "git", "token": "t"}))),
        None
    );
    assert_eq!(control.command(prompt("p")).result, Ok(()));
}

/// Security read of TH210: a request over the cap of the offer is declined at once, so that the
/// program does not wait for an answer that no person can give.
#[test]
fn th210_a_request_over_the_cap_of_the_offer_is_declined() {
    let mut control = Control::new(Program::ClaudeCode, PROCESS);
    for open in 0..OPEN_MOST {
        let mut request = command_request();
        request.id = ProgramRequestId::Text(format!("req-{open}"));
        assert_eq!(
            control.heard(&DriveEvent::Request(request)),
            Vec::<String>::new()
        );
    }
    let mut over = command_request();
    over.id = ProgramRequestId::Text("req-over".to_owned());
    let declined = control.heard(&DriveEvent::Request(over));
    assert_eq!(declined.len(), 1, "one line declines the request");
    let line: Value = serde_json::from_str(&declined[0]).expect("a JSON line");
    assert!(line.to_string().contains("req-over"), "{line}");
    assert!(line.to_string().contains("deny"), "{line}");
    let offer = control.changed().expect("an offer");
    assert_eq!(offer["requests"].as_array().map(Vec::len), Some(OPEN_MOST));
}

fn json_value() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<i64>().prop_map(Value::from),
        ".{0,12}".prop_map(Value::from),
        prop::sample::select(vec![
            "prompt",
            "answer",
            "stop",
            "end",
            "interrupt",
            "approval"
        ])
        .prop_map(Value::from),
    ];
    leaf.prop_recursive(3, 24, 6, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(Value::from),
            prop::collection::btree_map(
                prop::sample::select(vec![
                    "kind", "prompt", "process", "revision", "request", "answer", "target", "turn",
                    "decision", "selector", "answers", "key", "values", "id",
                ]),
                inner,
                0..5,
            )
            .prop_map(|map| Value::Object(
                map.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
            )),
        ]
    })
}

proptest! {
    #[test]
    fn th210_any_payload_is_applied_or_refused_without_a_panic(payload in json_value()) {
        let mut control = Control::new(Program::Codex, PROCESS);
        control.heard(&DriveEvent::Request(command_request()));
        let applied = control.command(payload);
        if applied.result.is_err() {
            prop_assert!(applied.lines.is_empty());
            prop_assert!(!applied.end);
        }
    }
}
