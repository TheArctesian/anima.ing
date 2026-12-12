//! The tools of the tree: their arguments, their wire form and their list.

use super::{BadCall, Place, TreeCall, list};
use crate::drive::{Mode, Program};
use crate::tree::LetterKind;
use serde_json::json;
use uuid::Uuid;

#[test]
fn thr_069_each_call_reads_again_from_its_wire_form() {
    let calls = [
        TreeCall::Children,
        TreeCall::Read {
            thread: Uuid::max(),
        },
        TreeCall::Stop {
            thread: Uuid::nil(),
        },
        TreeCall::Send {
            to: Uuid::max(),
            kind: LetterKind::Report,
            text: "done".into(),
        },
        TreeCall::Start {
            brief: "fix the test".into(),
            program: Program::Codex,
            model: Some("gpt-5".into()),
            mode: Some(Mode::Ask),
            place: Place::Folder("/work/repo/a".into()),
            machine: None,
            done: vec![crate::tree::DoneCheck::PersonApproved],
        },
    ];
    for call in calls {
        assert_eq!(TreeCall::from_wire(&call.wire()), Ok(call));
    }
    assert_eq!(list()["tools"].as_array().map(Vec::len), Some(5));
}

#[test]
fn thr_069_a_call_of_a_tool_of_the_tree_shows_as_agent_work() {
    let name = "mcp__anima_thread_Zx9__anima_thread_start";
    assert_eq!(crate::ToolKind::of(name), crate::ToolKind::Agent);
}

#[test]
fn thr_069_a_call_with_an_unknown_or_bad_argument_is_refused() {
    let parse = |name, args| TreeCall::parse(name, Some(&args));
    assert_eq!(
        parse("anima_thread_read", json!({ "thread": "x" })),
        Err(BadCall::Field("thread"))
    );
    assert_eq!(
        parse("anima_thread_children", json!({ "root": true })),
        Err(BadCall::Unknown("root".into()))
    );
    assert_eq!(
        parse(
            "anima_thread_start",
            json!({ "brief": "b", "program": "grok" })
        ),
        Err(BadCall::Field("program"))
    );
    assert_eq!(
        parse(
            "anima_thread_start",
            json!({ "brief": " ", "program": "codex" })
        ),
        Err(BadCall::Field("brief"))
    );
    assert_eq!(
        parse(
            "anima_thread_start",
            json!({ "brief": "b", "program": "codex", "folder": "/a" })
        ),
        Err(BadCall::Field("place"))
    );
    assert_eq!(
        parse(
            "anima_thread_send",
            json!({ "to": Uuid::nil(), "text": "" })
        ),
        Err(BadCall::Field("text"))
    );
    assert_eq!(parse("anima_devices", json!({})), Err(BadCall::Tool));
    assert_eq!(
        TreeCall::parse("anima_thread_children", Some(&json!([]))),
        Err(BadCall::Arguments)
    );
}
