//! The references and the reads of sessions on disk: temporary home folders with session files of
//! both programs, and a marker planted in each prompt, reply, reasoning and tool text.

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use chrono::{DateTime, TimeDelta, TimeZone as _, Utc};
use daemon_core::wire::{MOST_SESSION_ENTRIES, MOST_SESSION_REFERENCES, SessionReference};

use super::files::{self, SessionFile};
use super::reads::{changes, page};
use super::references::{clean_title, newest, program, program_name, reference};
use crate::control::Change;
use crate::drive::DriveEvent;
use crate::{Source, Thread};

/// A text that only the content of a session holds: no reference may carry it.
const MARKER: &str = "SECRET-MARKER-7f3a";

fn claude_lines() -> String {
    [
        format!(
            r#"{{"type":"user","timestamp":"2026-11-20T09:00:00Z","cwd":"/w/anima","message":{{"content":"Fix the login test\nthe key is {MARKER}"}}}}"#
        ),
        format!(
            r#"{{"type":"assistant","timestamp":"2026-11-20T09:00:01Z","message":{{"content":[{{"type":"thinking","thinking":"think {MARKER}"}}]}}}}"#
        ),
        format!(
            r#"{{"type":"assistant","timestamp":"2026-11-20T09:00:02Z","message":{{"content":[{{"type":"tool_use","id":"t1","name":"Bash","input":{{"command":"echo {MARKER}"}}}}]}}}}"#
        ),
        format!(
            r#"{{"type":"user","timestamp":"2026-11-20T09:00:03Z","message":{{"content":[{{"type":"tool_result","tool_use_id":"t1","content":"out {MARKER}"}}]}}}}"#
        ),
        format!(
            r#"{{"type":"assistant","timestamp":"2026-11-20T09:00:04Z","message":{{"stop_reason":"end_turn","content":[{{"type":"text","text":"Done {MARKER}"}}]}}}}"#
        ),
        format!(
            r#"{{"type":"user","timestamp":"2026-11-20T09:05:00Z","message":{{"content":"second prompt {MARKER}"}}}}"#
        ),
    ]
    .join("\n")
        + "\n"
}

fn codex_lines() -> String {
    [
        r#"{"timestamp":"2026-11-19T10:00:00Z","type":"session_meta","payload":{"id":"019a7c2e-0000-7000-8000-00000000c0de","cwd":"/w/site"}}"#.to_owned(),
        format!(
            r#"{{"timestamp":"2026-11-19T10:00:01Z","type":"event_msg","payload":{{"type":"user_message","message":"Run the tests\n{MARKER}"}}}}"#
        ),
        format!(
            r#"{{"timestamp":"2026-11-19T10:00:02Z","type":"response_item","payload":{{"type":"function_call","call_id":"c1","name":"shell","arguments":"{{\"command\":[\"echo\",\"{MARKER}\"]}}"}}}}"#
        ),
        format!(
            r#"{{"timestamp":"2026-11-19T10:00:03Z","type":"response_item","payload":{{"type":"function_call_output","call_id":"c1","output":"printed {MARKER}"}}}}"#
        ),
        format!(
            r#"{{"timestamp":"2026-11-19T10:00:04Z","type":"event_msg","payload":{{"type":"agent_message","message":"All green {MARKER}"}}}}"#
        ),
        r#"{"timestamp":"2026-11-19T10:00:05Z","type":"event_msg","payload":{"type":"task_complete"}}"#.to_owned(),
    ]
    .join("\n")
        + "\n"
}

fn home() -> tempfile::TempDir {
    let home = tempfile::tempdir().expect("a home");
    let project = home.path().join(".claude/projects/-w-anima");
    fs::create_dir_all(&project).expect("folders");
    fs::write(
        project.join("4f1d2c3b-0000-4000-8000-00000000c1a0.jsonl"),
        claude_lines(),
    )
    .expect("written");
    let day = home.path().join(".codex/sessions/2026/11/19");
    fs::create_dir_all(&day).expect("folders");
    fs::write(
        day.join("rollout-2026-11-19T10-00-00-019a7c2e-0000-7000-8000-00000000c0de.jsonl"),
        codex_lines(),
    )
    .expect("written");
    home
}

fn modified(file: &SessionFile) -> Option<DateTime<Utc>> {
    file.modified.map(DateTime::<Utc>::from)
}

fn references(home: &Path) -> Vec<SessionReference> {
    newest(
        files::find(home)
            .iter()
            .filter_map(|file| {
                let thread = files::glance(file).ok()?;
                reference(file.source, &thread, modified(file))
            })
            .collect(),
    )
}

#[test]
fn thr_287_a_reference_of_each_program_holds_no_prompt_reply_or_tool_text() {
    let home = home();
    let rows = references(home.path());
    assert_eq!(rows.len(), 2);
    let wire = serde_json::to_string(&rows).expect("json");
    assert!(!wire.contains(MARKER), "{wire}");
    assert!(!wire.contains("/w/"), "a reference holds no path: {wire}");
    let claude = rows
        .iter()
        .find(|row| row.program == "claude_code")
        .expect("a row");
    assert_eq!(claude.id, "4f1d2c3b-0000-4000-8000-00000000c1a0");
    assert_eq!(claude.title, "Fix the login test");
    assert_eq!(
        claude.started_at,
        Utc.with_ymd_and_hms(2026, 11, 20, 9, 0, 0).unwrap()
    );
    assert_eq!(
        claude.activity_at,
        Utc.with_ymd_and_hms(2026, 11, 20, 9, 5, 0).unwrap()
    );
    let codex = rows
        .iter()
        .find(|row| row.program == "codex")
        .expect("a row");
    assert_eq!(codex.id, "019a7c2e-0000-7000-8000-00000000c0de");
    assert_eq!(codex.title, "Run the tests");
    assert!(rows.iter().all(|row| row.repository.is_none()));
}

#[test]
fn thr_287_od_thr13_a_title_is_cleaned_of_control_and_format_characters_and_capped() {
    assert_eq!(clean_title("a\tb\u{7}c\u{202E}d \n e"), "a b c d e");
    assert_eq!(clean_title("  \u{200B} "), "");
    let long = "é".repeat(200);
    assert_eq!(clean_title(&long).chars().count(), 80);
    let thread = Thread {
        id: Some("abc".to_owned()),
        title: Some("x\u{1b}[31mred\u{2066}".to_owned()),
        last: Some(Utc::now()),
        ..Thread::default()
    };
    let row = reference(Source::Codex, &thread, None).expect("a row");
    assert_eq!(row.title, "x [31mred");
    assert!(!row.title.chars().any(char::is_control));
}

#[test]
fn k8_13_1_a_session_whose_id_the_wire_refuses_or_that_has_no_time_has_no_reference() {
    let at = Some(Utc::now());
    let named = |id: &str| Thread {
        id: Some(id.to_owned()),
        last: at,
        ..Thread::default()
    };
    assert!(reference(Source::ClaudeCode, &named("../etc/passwd"), None).is_none());
    assert!(reference(Source::ClaudeCode, &named(&"a".repeat(65)), None).is_none());
    assert!(reference(Source::ClaudeCode, &named("ok_id-1"), None).is_some());
    let timeless = Thread {
        id: Some("ok".to_owned()),
        ..Thread::default()
    };
    assert!(reference(Source::Codex, &timeless, None).is_none());
    let row = reference(Source::Codex, &timeless, at).expect("the time of the file");
    assert_eq!(row.started_at, row.activity_at);
}

#[test]
fn k8_13_1_more_than_256_sessions_keep_the_newest_by_activity() {
    let home = tempfile::tempdir().expect("a home");
    let project = home.path().join(".claude/projects/-w-many");
    fs::create_dir_all(&project).expect("folders");
    let start = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    for index in 0..300_i64 {
        let at = (start + TimeDelta::minutes(index)).to_rfc3339();
        // The time of the file runs the other way, so only the lines can give the order.
        let path = project.join(format!("session-{index:03}.jsonl"));
        fs::write(
            &path,
            format!(r#"{{"type":"user","timestamp":"{at}","message":{{"content":"p"}}}}"#) + "\n",
        )
        .expect("written");
        let backwards = SystemTime::now() - Duration::from_secs(u64::try_from(index).unwrap());
        fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(backwards))
            .expect("a time");
    }
    let rows = references(home.path());
    assert_eq!(rows.len(), MOST_SESSION_REFERENCES);
    assert_eq!(rows[0].id, "session-299");
    assert_eq!(rows[255].id, "session-044");
    assert!(
        rows.windows(2)
            .all(|pair| pair[0].activity_at >= pair[1].activity_at)
    );
}

#[test]
fn k8_13_1_one_row_for_each_program_and_id() {
    let at = Utc::now();
    let row = |program: &str, minutes| SessionReference {
        program: program.to_owned(),
        id: "same".to_owned(),
        repository: None,
        title: String::new(),
        started_at: at,
        activity_at: at + TimeDelta::minutes(minutes),
    };
    let rows = newest(vec![
        row("codex", 1),
        row("codex", 5),
        row("claude_code", 2),
    ]);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].activity_at, at + TimeDelta::minutes(5));
}

#[test]
fn k8_13_program_names_go_both_ways() {
    for source in [Source::ClaudeCode, Source::Codex] {
        assert_eq!(program(program_name(source)), Some(source));
    }
    assert_eq!(program("grok"), None);
}

fn read_changes(home: &Path, source: Source) -> Vec<(i64, Change)> {
    let file = files::find(home)
        .into_iter()
        .find(|file| file.source == source)
        .expect("a file");
    changes(&files::read(&file).expect("read").entries)
}

#[test]
fn thr_288_a_read_gives_each_step_with_sequences_that_only_increase() {
    let home = home();
    for source in [Source::ClaudeCode, Source::Codex] {
        let all = read_changes(home.path(), source);
        assert!(all.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert!(all.iter().all(|(sequence, _)| *sequence >= 1));
        let wire =
            serde_json::to_string(&all.iter().map(|(_, c)| c).collect::<Vec<_>>()).expect("json");
        assert!(wire.contains(MARKER), "the read carries the content");
        let output = all.iter().find_map(|(sequence, change)| match change {
            Change::Said {
                event: DriveEvent::ToolOutput { output, .. },
            } => Some((*sequence, output.clone())),
            _ => None,
        });
        let (sequence, output) = output.expect("a tool output");
        assert_eq!(
            sequence % 2,
            0,
            "an output has the even sequence of its call"
        );
        assert!(output.contains(MARKER));
    }
    let claude = read_changes(home.path(), Source::ClaudeCode);
    assert!(matches!(&claude[0].1, Change::Prompt { source, .. } if source == "session file"));
}

#[test]
fn thr_288_a_sequence_does_not_move_when_the_output_of_a_call_comes_later() {
    let home = home();
    let before = read_changes(home.path(), Source::Codex);
    let file = files::find(home.path())
        .into_iter()
        .find(|file| file.source == Source::Codex)
        .expect("a file");
    let mut text = fs::read_to_string(&file.path).expect("read");
    text.push_str(
        r#"{"timestamp":"2026-11-19T10:01:00Z","type":"event_msg","payload":{"type":"user_message","message":"again"}}"#,
    );
    text.push('\n');
    fs::write(&file.path, text).expect("written");
    let after = read_changes(home.path(), Source::Codex);
    assert_eq!(after.len(), before.len() + 1);
    for (old, new) in before.iter().zip(&after) {
        assert_eq!(old, new);
    }
}

#[test]
fn k8_13_2_a_page_holds_at_most_64_entries_after_the_sequence_asked() {
    let items: Vec<(i64, u32)> = (1..=200_u32).map(|n| (i64::from(n) * 2 - 1, n)).collect();
    let (newest_page, more) = page(items.clone(), None);
    assert_eq!(newest_page.len(), MOST_SESSION_ENTRIES);
    assert_eq!(newest_page.last().map(|item| item.1), Some(200));
    assert!(!more);
    let (first, more) = page(items.clone(), Some(0));
    assert_eq!(first.len(), MOST_SESSION_ENTRIES);
    assert_eq!(first[0], (1, 1));
    assert!(more);
    let (after, _) = page(items.clone(), Some(2));
    assert_eq!(
        after[0],
        (3, 2),
        "a sequence that is not in the list still pages"
    );
    let (end, more) = page(items, Some(399));
    assert_eq!(end, []);
    assert!(!more);
}

#[test]
fn k8_13_2_a_page_is_valid_for_every_after_property() {
    // A small property test: for each `after` and each length, the page is increasing, past
    // `after`, at most 64, and `more` says whether an item was left out after it.
    for length in [0_usize, 1, 63, 64, 65, 130] {
        let items: Vec<(i64, ())> = (0..length)
            .map(|n| (i64::try_from(n).unwrap() * 3 + 1, ()))
            .collect();
        for after in [None, Some(0), Some(1), Some(2), Some(100), Some(1_000)] {
            let (given, more) = page(items.clone(), after);
            assert!(given.len() <= MOST_SESSION_ENTRIES);
            assert!(given.windows(2).all(|pair| pair[0].0 < pair[1].0));
            let floor = after.unwrap_or(0);
            assert!(given.iter().all(|(sequence, ())| *sequence > floor));
            let last = given.last().map_or(floor, |item| item.0);
            let left = items.iter().any(|(sequence, ())| *sequence > last);
            assert_eq!(more, after.is_some() && left);
        }
    }
}
