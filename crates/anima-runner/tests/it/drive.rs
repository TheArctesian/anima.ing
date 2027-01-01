//! K12 Sections 7.1 step 6, 7.3 and 7.5 (TH193): the drive of the runner starts the program of the
//! catalogue only with the SHA-256 of its pin, gives it the prompt, sends its events as the entries
//! of the thread of the run, and ends the run with the end of its turn or with a stop. The program
//! is a script that plays Claude Code.

use std::{os::unix::fs::PermissionsExt as _, path::Path};

use anima_runner::install::Recipe;
use anima_runner_channel::message::{
    Program, RunState,
    from_runner::{Events, FromRunner},
};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use crate::given::{self, RESTRICTED, RUN, SIGN_IN};

const VERSION: &str = "2.1.0";
const SECRET: &str = "ghs_FAKEfake0123456789FAKEfake0123456789";

/// A Claude Code that writes what it heard, its home and its environment to `heard`, then says
/// one reply with a secret in it and ends its turn; `wait` keeps it until its input closes.
pub(crate) fn claude(heard: &Path, wait: bool) -> String {
    let heard = heard.display();
    let end = if wait {
        "cat > /dev/null".to_owned()
    } else {
        [
            r#"echo '{"type":"system","subtype":"init","session_id":"s","model":"m"}'"#.to_owned(),
            format!(
                r#"echo '{{"type":"assistant","message":{{"role":"assistant","content":[{{"type":"text","text":"pushed with {SECRET}"}}]}},"session_id":"s"}}'"#
            ),
            r#"echo '{"type":"result","subtype":"success","is_error":false,"result":"done","session_id":"s"}'"#.to_owned(),
        ]
        .join("\n")
    };
    format!(
        "#!/bin/sh\nread -r first\nread -r second\nprintf '%s\\n%s\\n%s\\n%s\\n%s\\n' \"$first\" \"$second\" \"$HOME\" \"$PWD\" \"$DISABLE_AUTOUPDATER\" > {heard}\n{end}\n"
    )
}

/// Installs `script` as the program of the catalogue, pinned to `pin` (its own SHA-256 when
/// `None`), and gives the catalogue.
pub(crate) fn install(programs: &Path, script: &str, pin: Option<[u8; 32]>) -> &'static [Recipe] {
    let folder = programs.join("claude_code").join(VERSION);
    std::fs::create_dir_all(&folder).expect("a folder");
    let binary = folder.join("claude");
    std::fs::write(&binary, script).expect("the program");
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).expect("a mode");
    let recipe = Recipe {
        program: Program::ClaudeCode,
        source: "https://claude.ai/install.sh",
        sha256: [0; 32],
        version: VERSION,
        arguments: &[],
        binary: "claude",
        binary_sha256: pin.unwrap_or_else(|| Sha256::digest(script.as_bytes()).into()),
        environment: &[("DISABLE_AUTOUPDATER", "1")],
    };
    Vec::leak(vec![recipe])
}

/// `start` with the API key `key` in place of the login file.
fn with_key(mut start: Value, key: &str) -> Value {
    use base64::Engine as _;
    start["signIn"]["form"] = json!("api_key");
    start["signIn"]["bytes"] = json!(base64::engine::general_purpose::STANDARD.encode(key));
    start
}

fn start() -> Value {
    let mut start = given::start(RUN);
    start["program"] = json!("claude_code");
    start
}

/// The frames of the run after `running`, up to `ended`: its events, and the outcome and cause.
pub(crate) async fn until_ended(
    runner: &mut given::Runner,
) -> (Vec<Events>, String, Option<String>) {
    for state in [RunState::Preparing, RunState::Running] {
        let FromRunner::State(reported) = runner.next_frame().await else {
            panic!("a state")
        };
        assert_eq!(reported.state, state);
    }
    let mut events = Vec::new();
    loop {
        match runner.next_frame().await {
            FromRunner::Events(batch) => events.push(batch),
            FromRunner::Ended(ended) => {
                return (
                    events,
                    ended.result.outcome.as_str().to_owned(),
                    ended
                        .result
                        .cause
                        .as_ref()
                        .map(|cause| cause.as_str().to_owned()),
                );
            }
            _ => {}
        }
    }
}

#[tokio::test]
async fn th193_a_pinned_program_gets_the_prompt_and_its_turn_becomes_the_thread_of_the_run() {
    given::clear_inheritable();
    let heard = tempfile::NamedTempFile::new().expect("a file");
    let programs = tempfile::tempdir().expect("a folder");
    let catalogue = install(programs.path(), &claude(heard.path(), false), None);
    let mut runner = given::runner_with(
        |mut parts| {
            parts.programs = programs.path().to_path_buf();
            given::vendor(catalogue)(parts)
        },
        RESTRICTED,
    );
    runner.next().await;
    runner.send(&start()).await;
    let (events, outcome, cause) = until_ended(&mut runner).await;
    assert_eq!((outcome.as_str(), cause), ("succeeded", None));

    let heard = std::fs::read_to_string(heard.path()).expect("what the program heard");
    let lines: Vec<&str> = heard.lines().collect();
    assert!(
        lines[0].contains("initialize"),
        "Claude Code is initialized first"
    );
    assert!(
        lines[1].contains("zq-prompt-marker"),
        "the prompt goes to the program"
    );
    assert!(
        lines[2].starts_with(&runner.runs().display().to_string()),
        "HOME is the run home"
    );
    assert!(
        lines[3].starts_with(&runner.work().display().to_string()),
        "the workspace"
    );
    assert_eq!(lines[4], "1", "the recipe turns the self-update off");

    let sequences: Vec<u64> = events.iter().map(|batch| batch.sequence).collect();
    assert_eq!(sequences, (1..=sequences.len() as u64).collect::<Vec<_>>());
    let last = events.last().expect("events");
    assert_eq!(last.summary["state"], "stopped");
    assert_eq!(last.summary["program"], "claude_code");
    assert_eq!(last.summary["runnerId"], RUN);
    let text = serde_json::to_string(
        &events
            .iter()
            .map(|batch| &batch.entries)
            .collect::<Vec<_>>(),
    )
    .expect("json");
    assert!(text.contains("pushed with"), "the reply is an entry");
    assert!(!text.contains(SECRET), "LOG-007: the entries are redacted");
    assert!(!text.contains(std::str::from_utf8(SIGN_IN).expect("text")));
}

#[tokio::test]
async fn th193_a_program_whose_sha256_is_not_its_pin_never_runs() {
    given::clear_inheritable();
    let heard = tempfile::NamedTempFile::new().expect("a file");
    std::fs::remove_file(heard.path()).expect("removed");
    let programs = tempfile::tempdir().expect("a folder");
    let catalogue = install(programs.path(), &claude(heard.path(), false), Some([7; 32]));
    let mut runner = given::runner_with(
        |mut parts| {
            parts.programs = programs.path().to_path_buf();
            given::vendor(catalogue)(parts)
        },
        RESTRICTED,
    );
    runner.next().await;
    runner.send(&start()).await;
    let (events, outcome, cause) = until_ended(&mut runner).await;
    assert_eq!(
        (outcome.as_str(), cause.as_deref()),
        ("failed", Some("program_mismatch"))
    );
    assert!(events.is_empty());
    assert!(!heard.path().exists(), "the program never started");
}

#[tokio::test]
async fn k12_7_5_a_stop_closes_the_input_of_the_program_and_ends_the_run_with_its_reason() {
    given::clear_inheritable();
    let heard = tempfile::NamedTempFile::new().expect("a file");
    let programs = tempfile::tempdir().expect("a folder");
    let catalogue = install(programs.path(), &claude(heard.path(), true), None);
    let mut runner = given::runner_with(
        |mut parts| {
            parts.programs = programs.path().to_path_buf();
            given::vendor(catalogue)(parts)
        },
        RESTRICTED,
    );
    runner.next().await;
    runner.send(&start()).await;
    for _ in 0..100 {
        if std::fs::read_to_string(heard.path()).is_ok_and(|text| !text.is_empty()) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    runner
        .send(&json!({"type": "stop", "run": RUN, "reason": "bot_stopped"}))
        .await;
    let (events, outcome, cause) = until_ended(&mut runner).await;
    assert_eq!(
        (outcome.as_str(), cause.as_deref()),
        ("stopped", Some("bot_stopped"))
    );
    let last = events.last().expect("the last entry");
    assert_eq!(last.summary["state"], "stopped");
}

#[tokio::test]
async fn thr_344_claude_code_gets_its_key_in_its_environment_only() {
    given::clear_inheritable();
    let heard = tempfile::NamedTempFile::new().expect("a file");
    let programs = tempfile::tempdir().expect("a folder");
    let seen = "$ANTHROPIC_API_KEY|$*|$(ls -A \"$HOME/.claude\")";
    let script = claude(heard.path(), false).replace("$DISABLE_AUTOUPDATER", seen);
    let catalogue = install(programs.path(), &script, None);
    let mut runner = given::runner_with(
        |mut parts| {
            parts.programs = programs.path().to_path_buf();
            given::vendor(catalogue)(parts)
        },
        RESTRICTED,
    );
    runner.next().await;
    runner.send(&with_key(start(), "zq-fake-key")).await;
    let (_, outcome, cause) = until_ended(&mut runner).await;
    assert_eq!((outcome.as_str(), cause), ("succeeded", None));

    let heard = std::fs::read_to_string(heard.path()).expect("what the program heard");
    let line = heard.lines().nth(4).expect("the key, arguments and files");
    let parts: Vec<&str> = line.split('|').collect();
    assert_eq!(parts[0], "zq-fake-key");
    assert!(!parts[1].contains("zq-fake-key"), "never an argument");
    assert_eq!(parts[2], "", "no login file");
}

#[tokio::test]
async fn thr_344_a_key_that_breaks_its_form_starts_no_program() {
    given::clear_inheritable();
    let heard = tempfile::NamedTempFile::new().expect("a file");
    let programs = tempfile::tempdir().expect("a folder");
    let catalogue = install(programs.path(), &claude(heard.path(), false), None);
    let mut runner = given::runner_with(given::vendor(catalogue), RESTRICTED);
    runner.next().await;
    runner.send(&with_key(start(), "two\nlines")).await;
    let FromRunner::State(reported) = runner.next_frame().await else {
        panic!("a state")
    };
    assert_eq!(reported.state, RunState::Preparing);
    let FromRunner::Ended(ended) = runner.next_frame().await else {
        panic!("the end")
    };
    let cause = ended.result.cause.expect("a cause");
    assert_eq!(cause.as_str(), "secret_failed");
}
