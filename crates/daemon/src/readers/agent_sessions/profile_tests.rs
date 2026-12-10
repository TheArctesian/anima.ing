//! The folders of the account profiles of the runner (AU-18, K8 Section 4): each is read once, a
//! session counts in one folder only, and no credential file is read.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use daemon_core::agent_usage::Source;
use serde_json::json;

use super::AgentSessions;
use super::tests::{CODEX_CALL, claude_line, codex_meta, find, home, scan, settings, write};

/// Writes the record of the runner in `threads`, of `mode`, with `profiles`.
fn record(threads: &Path, profiles: &serde_json::Value, mode: u32) {
    fs::create_dir_all(threads).expect("a folder");
    let file = threads.join("threads.json");
    let text = json!({ "limits": {}, "threads": [], "profiles": profiles });
    fs::write(&file, text.to_string()).expect("written");
    fs::set_permissions(&file, fs::Permissions::from_mode(mode)).expect("a mode");
}

fn claude_profile(handle: &str, folder: &Path) -> serde_json::Value {
    json!({ "program": "claude_code", "handle": handle, "folder": folder })
}

fn sessions(home: &Path, threads: &Path) -> AgentSessions {
    AgentSessions::new(home.to_owned(), false, settings(home)).with_profiles_of(threads.to_owned())
}

#[test]
fn r_profileusage_the_sessions_of_a_profile_folder_are_counted() {
    let home = home();
    let app = home.path().join("code/app");
    let elsewhere = tempfile::tempdir().expect("a folder");
    let work = elsewhere.path().join("claude-work");
    write(
        &work.join("projects/-code-app/w1.jsonl"),
        &[claude_line(&app, 4)],
    );
    // Beside the sessions, files that are never read.
    write(&work.join(".credentials.json"), &[claude_line(&app, 900)]);
    write(&work.join("settings.json"), &[claude_line(&app, 900)]);
    let codex_home = elsewhere.path().join("codex-work");
    write(
        &codex_home.join("sessions/2026/11/08/rollout-2026-11-08T11-00-00-c1.jsonl"),
        &[codex_meta("c1", None, &app), CODEX_CALL.to_owned()],
    );
    write(
        &codex_home.join("auth.json"),
        &[codex_meta("c9", None, &app)],
    );
    let threads = home.path().join("daemon/threads");
    let codex = json!({ "program": "codex", "handle": "ops", "folder": codex_home });
    record(
        &threads,
        &json!([claude_profile("work", &work), codex]),
        0o600,
    );

    let days = scan(&mut sessions(home.path(), &threads));
    let ids: Vec<&str> = days.iter().map(|day| day.id.as_str()).collect();
    assert_eq!(days.len(), 4, "s1, t1, and one of each profile: {ids:?}");
    let profile = find(&days, Source::ClaudeCode, "w1");
    assert_eq!(
        profile.models[0].tokens.output, 4,
        "no credential file read"
    );
    assert_eq!(profile.repository.as_deref(), Some("github.com/me/app"));
    assert_eq!(find(&days, Source::Codex, "c1").tool_calls, 1);
    assert!(!ids.contains(&"c9"), "auth.json is not read");
}

#[test]
fn r_profileusage_a_profile_folder_that_is_the_usual_one_is_read_once() {
    let home = home();
    let linked = home.path().join("linked-claude");
    crate::test_links::symlink(home.path().join(".claude"), &linked).expect("a link");
    let threads = home.path().join("daemon/threads");
    record(&threads, &json!([claude_profile("same", &linked)]), 0o600);

    let days = scan(&mut sessions(home.path(), &threads));
    assert_eq!(days.len(), 2, "s1 and t1, each once");
    assert_eq!(
        find(&days, Source::ClaudeCode, "s1").models[0]
            .tokens
            .output,
        15,
        "the session and its sub-agent, not twice"
    );
}

#[test]
fn r_profileusage_a_session_copied_into_a_profile_folder_counts_once() {
    let home = home();
    let app = home.path().join("code/app");
    let copy = home.path().join("claude-copy");
    write(
        &copy.join("projects/-code-app/s1.jsonl"),
        &[claude_line(&app, 10)],
    );
    let threads = home.path().join("daemon/threads");
    record(&threads, &json!([claude_profile("copy", &copy)]), 0o600);

    let mut reader = sessions(home.path(), &threads);
    let days = scan(&mut reader);
    assert_eq!(
        find(&days, Source::ClaudeCode, "s1").models[0]
            .tokens
            .output,
        15,
        "the usual folder holds the session; its copy is not added"
    );
}

#[test]
fn r_profileusage_a_record_that_others_can_write_names_no_folder() {
    let home = home();
    let app = home.path().join("code/app");
    let work = home.path().join("claude-work");
    write(
        &work.join("projects/-code-app/w1.jsonl"),
        &[claude_line(&app, 4)],
    );
    let threads = home.path().join("daemon/threads");
    record(&threads, &json!([claude_profile("work", &work)]), 0o666);
    assert_eq!(scan(&mut sessions(home.path(), &threads)).len(), 2);

    record(
        &threads,
        &json!([claude_profile("Bad Handle", &work)]),
        0o600,
    );
    assert_eq!(
        scan(&mut sessions(home.path(), &threads)).len(),
        2,
        "a profile that breaks its rule"
    );

    fs::write(threads.join("threads.json"), "{ not json").expect("written");
    assert_eq!(
        scan(&mut sessions(home.path(), &threads)).len(),
        2,
        "a record that does not read names no folder"
    );
}

#[test]
fn r_profileusage_a_profile_added_later_is_read_at_the_next_scan() {
    let home = home();
    let app = home.path().join("code/app");
    let work = home.path().join("claude-work");
    write(
        &work.join("projects/-code-app/w1.jsonl"),
        &[claude_line(&app, 4)],
    );
    let threads = home.path().join("daemon/threads");
    let mut reader = sessions(home.path(), &threads);
    assert_eq!(scan(&mut reader).len(), 2, "no record yet");
    record(&threads, &json!([claude_profile("work", &work)]), 0o600);
    let days = scan(&mut reader);
    assert_eq!(days.len(), 1, "only the new session");
    assert_eq!(days[0].id, "w1");
}
