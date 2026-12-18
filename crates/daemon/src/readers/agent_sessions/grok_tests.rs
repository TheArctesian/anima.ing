//! The sessions of Grok in `~/.grok/sessions` or `GROK_HOME` (AU-20, K8 Section 4).

use std::path::Path;

use daemon_core::agent_usage::Source;

use super::AgentSessions;
use super::tests::{MARKER, find, home, scan, settings, write};

const SESSION: &str = "019d6f2a-5b3c-7e41-9a8d-1c2e3f4a5b6c";

fn turn(output: u64) -> String {
    format!(
        r#"{{"timestamp":1795206943,"params":{{"sessionId":"{SESSION}","update":{{"sessionUpdate":"turn_completed","prompt_id":"{MARKER}","usage":{{"inputTokens":100,"outputTokens":{output},"cachedReadTokens":40,"modelUsage":{{"grok-4.7-build":{{"inputTokens":100,"outputTokens":{output},"cachedReadTokens":40}}}}}}}}}}}}"#
    )
}

/// The name Grok gives the folder of a working folder: its path, percent-encoded.
fn encoded(folder: &Path) -> String {
    folder
        .display()
        .to_string()
        .replace('%', "%25")
        .replace('/', "%2F")
}

fn grok_session(grok: &Path, cwd: &Path, id: &str, output: u64) {
    let session = grok.join("sessions").join(encoded(cwd)).join(id);
    write(&session.join("updates.jsonl"), &[turn(output)]);
    write(&session.join("chat.jsonl"), &[turn(999)]);
    write(&session.join("session.json"), &[turn(999)]);
}

#[test]
fn au_20_a_scan_counts_each_grok_session_with_the_repository_of_its_folder() {
    let home = home();
    let root = home.path();
    let grok = root.join(".grok");
    grok_session(&grok, &root.join("code/app"), SESSION, 7);
    grok_session(&grok, &root.join("private/app"), "s-private", 5);
    write(
        &grok.join("sessions/not-a-path/s-bad/updates.jsonl"),
        &[turn(3)],
    );
    write(&grok.join("auth.json"), &[turn(999)]);
    let mut sessions = AgentSessions::new(root.to_owned(), false, settings(root));
    let days = scan(&mut sessions);
    let grok_days: Vec<_> = days
        .iter()
        .filter(|day| day.source == Source::Grok)
        .collect();
    assert_eq!(
        grok_days.len(),
        1,
        "the private folder is excluded and a name that is no path is not read"
    );
    let day = find(&days, Source::Grok, SESSION);
    assert_eq!(
        (day.prompts, day.models[0].tokens.output),
        (1, 7),
        "updates.jsonl only"
    );
    assert_eq!(day.models[0].model, "grok-4.7-build");
    assert_eq!(day.repository.as_deref(), Some("github.com/me/app"));
    assert!(!format!("{days:?}").contains(MARKER));
    assert!(!format!("{days:?}").contains(&root.display().to_string()));
}

#[test]
fn au_20_grok_home_names_the_folder_of_the_grok_sessions() {
    let home = home();
    let root = home.path();
    grok_session(&root.join(".grok"), &root.join("code/app"), "s-usual", 1);
    grok_session(
        &root.join("elsewhere/grok"),
        &root.join("code/app"),
        SESSION,
        2,
    );
    let mut sessions = AgentSessions::new(root.to_owned(), false, settings(root))
        .with_grok_home(root.join("elsewhere/grok"));
    let days = scan(&mut sessions);
    let ids: Vec<&str> = days
        .iter()
        .filter(|day| day.source == Source::Grok)
        .map(|day| day.id.as_str())
        .collect();
    assert_eq!(ids, [SESSION]);
}
