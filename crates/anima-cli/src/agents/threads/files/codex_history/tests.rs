use std::io::Cursor;

use agent_threads::drive::{CodexDecoder, DriveEvent, TurnOutcome};
use serde_json::Value;

use super::{retained_codex, scan};
use crate::agents::threads::find;

const SESSION: &str = "019058ad-3521-78d3-bdeb-5e21ff5bdfff";
const HEADER: &str =
    r#"{"type":"session_meta","payload":{"id":"019058ad-3521-78d3-bdeb-5e21ff5bdfff"}}"#;
const START: &str =
    r#"{"type":"event_msg","payload":{"type":"task_started","turn_id":"shared-turn"}}"#;
const END: &str =
    r#"{"type":"event_msg","payload":{"type":"task_complete","turn_id":"shared-turn"}}"#;
const PROMPT: &str =
    r#"{"type":"event_msg","payload":{"type":"user_message","message":"Earlier question"}}"#;
const REPLY: &str =
    r#"{"type":"event_msg","payload":{"type":"agent_message","message":"Earlier answer"}}"#;

fn lines(frames: &[&str]) -> String {
    format!("{}\n", frames.join("\n"))
}

#[test]
fn retained_rollout_names_the_same_session_and_completed_turn_as_app_server() {
    let home = tempfile::tempdir().expect("synthetic home");
    let folder = home.path().join(".codex/sessions/2026/12/04");
    std::fs::create_dir_all(&folder).expect("session path");
    std::fs::write(
        folder.join(format!("rollout-retained-{SESSION}.jsonl")),
        lines(&[HEADER, START, PROMPT, REPLY, END]),
    )
    .expect("fixture file");
    let file_named = find(home.path(), SESSION).expect("the local Codex session lookup");
    let excerpt = retained_codex(&file_named, SESSION).expect("exact local rollout");

    let live_session = br#"{"method":"thread/started","params":{"thread":{"id":"019058ad-3521-78d3-bdeb-5e21ff5bdfff"}}}"#;
    let live_completion = br#"{"method":"turn/completed","params":{"threadId":"019058ad-3521-78d3-bdeb-5e21ff5bdfff","turn":{"id":"shared-turn","status":"completed"}}}"#;
    let mut live = CodexDecoder::new();
    assert!(
        matches!(&live.read(live_session)[..], [DriveEvent::Session { id, .. }] if id == &excerpt.session)
    );
    assert!(live.read(live_completion).iter().any(|event| matches!(
        event,
        DriveEvent::TurnEnded {
            outcome: TurnOutcome::Completed,
            ..
        }
    )));
    let completion: Value =
        serde_json::from_slice(live_completion).expect("paired app-server fixture");
    assert_eq!(
        excerpt.turns[0].source_turn,
        completion["params"]["turn"]["id"]
    );
    assert_eq!(
        excerpt.turns[0].entries[0].text.as_deref(),
        Some("Earlier question")
    );
    assert_eq!(
        excerpt.turns[0].entries[1].text.as_deref(),
        Some("Earlier answer")
    );
    assert!(!excerpt.limited);
}

#[test]
fn wrong_session_missing_completion_and_untrusted_boundary_do_not_supply_turns() {
    let complete = lines(&[HEADER, START, PROMPT, REPLY, END]);
    assert!(
        scan(
            &mut Cursor::new(complete),
            "019058ad-3521-78d3-bdeb-5e21ff5bdffe",
            false
        )
        .is_err()
    );
    for source in [
        lines(&[HEADER, START, PROMPT, REPLY]),
        lines(&[
            HEADER,
            START,
            PROMPT,
            REPLY,
            &END.replace("shared-turn", "other-turn"),
        ]),
        format!("{}{END}", lines(&[HEADER, START, PROMPT, REPLY])),
    ] {
        let excerpt = scan(&mut Cursor::new(source), SESSION, false).expect("verified header");
        assert!(excerpt.limited);
        assert!(excerpt.turns.is_empty());
    }
    let duplicate = lines(&[HEADER, START, PROMPT, END, START, REPLY, END]);
    assert!(scan(&mut Cursor::new(duplicate), SESSION, false).is_err());
    let foreign = lines(&[
        HEADER,
        START,
        r#"{"type":"event_msg","payload":{"type":"agent_message","thread_id":"foreign"}}"#,
        END,
    ]);
    assert!(scan(&mut Cursor::new(foreign), SESSION, false).is_err());
}

#[test]
fn a_line_over_the_budget_cannot_supply_a_boundary() {
    let too_long = "x".repeat(usize::try_from(super::super::retained::MAX_LINE).unwrap() + 2);
    let excerpt = scan(
        &mut Cursor::new(lines(&[HEADER, START, &too_long, END])),
        SESSION,
        false,
    )
    .expect("verified header");
    assert!(excerpt.limited);
    assert!(excerpt.turns.is_empty());
}

#[test]
fn a_completed_turn_after_an_interrupted_turn_is_still_shown() {
    let aborted = r#"{"type":"event_msg","payload":{"type":"turn_aborted","turn_id":"first"}}"#;
    let first = START.replace("shared-turn", "first");
    let second = START.replace("shared-turn", "second");
    let end = END.replace("shared-turn", "second");
    let source = lines(&[
        HEADER, &first, PROMPT, aborted, &second, PROMPT, REPLY, &end,
    ]);
    let excerpt = scan(&mut Cursor::new(source), SESSION, false).expect("header");
    assert_eq!(excerpt.turns.len(), 1);
}
