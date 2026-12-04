use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use tempfile::tempdir;

use crate::agents::threads;

use super::retained_claude;

const SESSION: &str = "ca310000-0000-0000-0000-000000000001";
const FOREIGN: &str = "ca310000-0000-0000-0000-000000000002";
const COMPLETE: &str = "ca310000-0000-0000-0000-000000000003";

fn file(home: &Path, records: &[Value]) -> threads::files::SessionFile {
    let dir = home.join(".claude/projects/-synthetic");
    fs::create_dir_all(&dir).unwrap();
    let mut lines = String::new();
    for record in records {
        writeln!(lines, "{record}").expect("a fixture line can be written to a string");
    }
    fs::write(dir.join(format!("{SESSION}.jsonl")), lines).unwrap();
    threads::find(home, SESSION).unwrap()
}

fn prompt(session: &str, text: &str) -> Value {
    json!({"type":"user","sessionId":session,"message":{"content":text}})
}

fn reply(text: &str, stop: Option<&str>) -> Value {
    json!({"type":"assistant","sessionId":SESSION,"uuid":COMPLETE,"message":{
        "content":[{"type":"text","text":text}], "stop_reason":stop
    }})
}

#[test]
fn only_completed_selected_turns_are_returned_under_local_file_authority() {
    let home = tempdir().unwrap();
    let file = file(
        home.path(),
        &[
            prompt(SESSION, "First prompt"),
            reply("Finished reply", Some("end_turn")),
            prompt(SESSION, "Pending prompt"),
            reply("Unfinished reply", None),
        ],
    );
    let excerpt = retained_claude(&file, SESSION).unwrap();
    assert!(excerpt.limited);
    assert_eq!(excerpt.turns.len(), 1);
    let turn = &excerpt.turns[0];
    assert_eq!(turn.entries[0].text.as_deref(), Some("First prompt"));
    assert_eq!(turn.entries[1].text.as_deref(), Some("Finished reply"));
    assert_eq!(turn.entries[2].kind, "turn_end");
    assert!(retained_claude(&file, FOREIGN).is_err());
}

#[test]
fn mismatched_and_unbound_chat_records_cannot_supply_any_entries() {
    let home = tempdir().unwrap();
    for foreign in [
        prompt(FOREIGN, "foreign"),
        json!({"type":"user","message":{"content":"unbound"}}),
    ] {
        let file = file(
            home.path(),
            &[
                prompt(SESSION, "First prompt"),
                reply("Finished", Some("end_turn")),
                foreign,
            ],
        );
        assert!(retained_claude(&file, SESSION).is_err());
    }
}
