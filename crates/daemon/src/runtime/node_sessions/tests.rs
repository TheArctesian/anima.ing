//! The sessions of this computer for the hub, on temporary home folders with session files of
//! both programs: a marker planted in each prompt, reply and tool text must reach a read and no
//! reference.

// The poll tests keep a daemon token, which on macOS goes to the login Keychain; like the push tests, they run on Linux.
#[cfg(target_os = "linux")]
mod poll;

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use daemon_core::wire::{
    MOST_SESSION_ENTRIES, SessionContent, SessionContentState, SessionRead, after_sequence,
};
use uuid::Uuid;

use super::references::Scanner;
use super::{Project, project, reads};
use crate::config::agent_usage::UsageSettings;

const MARKER: &str = "SECRET-MARKER-91b4";
const CLAUDE_ID: &str = "4f1d2c3b-0000-4000-8000-00000000c1a0";
const CODEX_ID: &str = "019a7c2e-0000-7000-8000-00000000c0de";

fn write_sessions(user: &Path, turns: usize) {
    let project = user.join(".claude/projects/-w-anima");
    fs::create_dir_all(&project).unwrap();
    let mut claude = String::new();
    for turn in 0..turns {
        writeln!(claude,
            r#"{{"type":"user","timestamp":"2026-11-20T09:00:00Z","cwd":"/w/anima","message":{{"content":"Fix the login test\nprompt {turn} {MARKER}"}}}}"#
        ).unwrap();
        writeln!(claude,
            r#"{{"type":"assistant","timestamp":"2026-11-20T09:00:01Z","message":{{"content":[{{"type":"tool_use","id":"t{turn}","name":"Bash","input":{{"command":"echo {MARKER}"}}}}]}}}}"#
        ).unwrap();
        writeln!(claude,
            r#"{{"type":"user","timestamp":"2026-11-20T09:00:02Z","message":{{"content":[{{"type":"tool_result","tool_use_id":"t{turn}","content":"out {MARKER}"}}]}}}}"#
        ).unwrap();
        writeln!(claude,
            r#"{{"type":"assistant","timestamp":"2026-11-20T09:00:03Z","message":{{"stop_reason":"end_turn","content":[{{"type":"text","text":"Done {MARKER}"}}]}}}}"#
        ).unwrap();
    }
    fs::write(project.join(format!("{CLAUDE_ID}.jsonl")), claude).unwrap();
    let day = user.join(".codex/sessions/2026/11/19");
    fs::create_dir_all(&day).unwrap();
    let codex = [
        format!(
            r#"{{"timestamp":"2026-11-19T10:00:00Z","type":"session_meta","payload":{{"id":"{CODEX_ID}","cwd":"/w/site"}}}}"#
        ),
        format!(
            r#"{{"timestamp":"2026-11-19T10:00:01Z","type":"event_msg","payload":{{"type":"user_message","message":"Run the tests\n{MARKER}"}}}}"#
        ),
        format!(
            r#"{{"timestamp":"2026-11-19T10:00:04Z","type":"event_msg","payload":{{"type":"agent_message","message":"All green {MARKER}"}}}}"#
        ),
    ]
    .join("\n")
        + "\n";
    fs::write(
        day.join(format!("rollout-2026-11-19T10-00-00-{CODEX_ID}.jsonl")),
        codex,
    )
    .unwrap();
}

fn user(turns: usize) -> tempfile::TempDir {
    let user = tempfile::tempdir().unwrap();
    write_sessions(user.path(), turns);
    user
}

fn excluding(folder: &str) -> UsageSettings {
    UsageSettings {
        excluded_folders: vec![PathBuf::from(folder)],
        ..UsageSettings::default()
    }
}

#[test]
fn thr_287_the_references_of_both_programs_hold_no_prompt_reply_or_tool_text() {
    let user = user(2);
    let mut scanner = Scanner::new(user.path().to_path_buf());
    let rows = scanner.scan(Some(&UsageSettings::default()));
    let mut ids: Vec<_> = rows.iter().map(|row| row.id.as_str()).collect();
    ids.sort_unstable();
    assert_eq!(ids, [CODEX_ID, CLAUDE_ID]);
    let wire = serde_json::to_string(&rows).unwrap();
    assert!(!wire.contains(MARKER), "{wire}");
    assert!(!wire.contains("/w/"), "{wire}");
    assert!(!wire.contains("prompt 1"), "{wire}");
    // A second scan of the same files reads from the cache and gives the same list.
    assert_eq!(scanner.scan(Some(&UsageSettings::default())), rows);
}

#[test]
fn thr_287_a_secret_in_the_title_of_a_session_is_redacted() {
    let user = tempfile::tempdir().unwrap();
    let project = user.path().join(".claude/projects/-w-keys");
    fs::create_dir_all(&project).unwrap();
    let key = "ghp_FAKEfake0123456789FAKEfake0123456789";
    fs::write(
        project.join("5e5e5e5e-0000-4000-8000-000000000001.jsonl"),
        format!(
            r#"{{"type":"user","timestamp":"2026-11-20T09:00:00Z","message":{{"content":"use {key} to push"}}}}"#
        ) + "\n",
    )
    .unwrap();
    let rows = Scanner::new(user.path().to_path_buf()).scan(Some(&UsageSettings::default()));
    assert_eq!(rows.len(), 1);
    assert!(!rows[0].title.contains(key), "{}", rows[0].title);
    assert!(rows[0].title.starts_with("use "));
}

#[test]
fn thr_009_ais_008_an_excluded_folder_and_settings_that_are_off_name_no_session() {
    let user = user(1);
    let mut scanner = Scanner::new(user.path().to_path_buf());
    let rows = scanner.scan(Some(&excluding("/w/site")));
    assert_eq!(
        rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(),
        [CLAUDE_ID]
    );
    assert_eq!(scanner.scan(None), []);
    assert_eq!(
        project(user.path(), None, &excluding("/w")),
        Project::Excluded
    );
    assert_eq!(
        project(user.path(), None, &UsageSettings::default()),
        Project::Shared(None)
    );
}

fn read(program: &str, id: &str, after: Option<&str>) -> SessionRead {
    SessionRead {
        read: Uuid::now_v7(),
        program: program.to_owned(),
        id: id.to_owned(),
        after: after.map(str::to_owned),
    }
}

fn content_text(content: &SessionContent) -> String {
    serde_json::to_string(&content.entries).unwrap()
}

#[test]
fn thr_288_a_read_gives_the_entries_of_the_session_within_the_wire_limits() {
    let user = user(40);
    let settings = UsageSettings::default();
    let device = Uuid::now_v7();
    let asked = read("claude_code", CLAUDE_ID, None);
    let newest = reads::answer(user.path(), &settings, device, &asked);
    assert_eq!(newest.state, SessionContentState::Read);
    assert_eq!(newest.read, asked.read);
    assert_eq!(newest.device, device);
    assert_eq!(newest.entries.len(), MOST_SESSION_ENTRIES);
    assert!(!newest.more);
    assert!(newest.fits(None));
    assert!(content_text(&newest).contains(MARKER));
    let first = reads::answer(
        user.path(),
        &settings,
        device,
        &read("claude_code", CLAUDE_ID, Some("0")),
    );
    assert!(first.fits(Some(0)));
    assert!(first.more);
    assert_eq!(first.entries[0].sequence, 1);
    let last = first.entries.last().unwrap().sequence.to_string();
    let next = reads::answer(
        user.path(),
        &settings,
        device,
        &read("claude_code", CLAUDE_ID, Some(&last)),
    );
    assert!(next.fits(after_sequence(&last)));
    assert!(next.entries[0].sequence > first.entries.last().unwrap().sequence);
    let codex = reads::answer(
        user.path(),
        &settings,
        device,
        &read("codex", CODEX_ID, None),
    );
    assert_eq!(codex.state, SessionContentState::Read);
    assert!(content_text(&codex).contains("All green"));
}

#[test]
fn thr_288_a_read_of_a_session_this_computer_does_not_give_is_gone() {
    let user = user(1);
    let settings = UsageSettings::default();
    let device = Uuid::now_v7();
    for asked in [
        read("claude_code", "00000000-0000-4000-8000-000000000000", None),
        read("codex", CLAUDE_ID, None),
        read("grok", CLAUDE_ID, None),
        read("claude_code", "../../.ssh/id_ed25519", None),
        read("claude_code", CLAUDE_ID, Some("-1")),
        read("claude_code", CLAUDE_ID, Some("12a")),
    ] {
        let answer = reads::answer(user.path(), &settings, device, &asked);
        assert_eq!(answer.state, SessionContentState::Gone, "{:?}", asked.id);
        assert!(answer.entries.is_empty() && !answer.more);
        assert!(answer.fits(None));
    }
    let excluded = reads::answer(
        user.path(),
        &excluding("/w/site"),
        device,
        &read("codex", CODEX_ID, None),
    );
    assert_eq!(excluded.state, SessionContentState::Gone);
}

/// R-769: while the switch of OD-THR19 is off, each read is `not_shared` with no content,
/// also for a session that this computer has, and for an identifier that a hostile hub made.
#[test]
fn th202_a_read_while_the_switch_is_off_is_not_shared_and_carries_nothing() {
    let user = user(2);
    let home = tempfile::tempdir().unwrap();
    let home = crate::config::home::Home::at(home.path().join("daemon"));
    let rule = super::sharing(&home);
    assert!(matches!(rule, super::Sharing::NotShared), "{rule:?}");
    let device = Uuid::now_v7();
    for asked in [
        read("claude_code", CLAUDE_ID, None),
        read("codex", CODEX_ID, Some("0")),
        read("claude_code", "../../.ssh/id_ed25519", None),
    ] {
        let answer = reads::answer_by(&rule, user.path(), device, &asked);
        assert_eq!(
            answer.state,
            SessionContentState::NotShared,
            "{:?}",
            asked.id
        );
        assert_eq!((answer.read, answer.device), (asked.read, device));
        assert!(answer.entries.is_empty() && !answer.more);
        assert!(answer.fits(None));
        assert!(!serde_json::to_string(&answer).unwrap().contains(MARKER));
    }
    let unnamed = reads::answer_by(
        &super::Sharing::Unnamed,
        user.path(),
        device,
        &read("claude_code", CLAUDE_ID, None),
    );
    assert_eq!(unnamed.state, SessionContentState::Gone);
    let shared = reads::answer_by(
        &super::Sharing::Shared(UsageSettings::default()),
        user.path(),
        device,
        &read("claude_code", CLAUDE_ID, None),
    );
    assert_eq!(shared.state, SessionContentState::Read);
}
