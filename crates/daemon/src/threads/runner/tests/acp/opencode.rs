//! `OpenCode` in the runner (TH262), with the recorded lines of `OpenCode` 2.7.0.

use agent_threads::control::Change;
use agent_threads::drive::{DriveEvent, Mode, Program};
use serde_json::Value;

use super::{counter, row, writes};
use crate::threads::runner::thread::{Step, Thread};

const RECORDED: &str =
    include_str!("../../../../../../agent-threads/src/drive/tests/fixtures/opencode-setup.jsonl");
const INITIALIZED: usize = 0;
const NO_MODEL: usize = 1;
const NEW: usize = 2;
const BUILD: usize = 3;
const PLAN: usize = 5;
const NAMED: usize = 6;
const WITH_INPUT: usize = 7;
const REFUSED: usize = 9;

fn hears(thread: &mut Thread, line: usize) -> Vec<Step> {
    let line = RECORDED.lines().nth(line).expect("a recorded line");
    thread.line(line, &mut counter())
}

fn begun(mode: Mode) -> Thread {
    let mut row = row(Program::Opencode);
    row.mode = mode;
    let mut thread = Thread::new(row, None, None);
    thread.begin("/hello");
    thread
}

/// A thread whose first prompt went.
fn working() -> Thread {
    let mut thread = begun(Mode::Ask);
    for line in [INITIALIZED, NEW, BUILD] {
        hears(&mut thread, line);
    }
    thread
}

fn said(steps: &[Step]) -> Vec<&DriveEvent> {
    steps
        .iter()
        .filter_map(|step| match step {
            Step::Change(Change::Said { event, .. }) => Some(event),
            _ => None,
        })
        .collect()
}

fn says(steps: &[Step], words: &str) -> bool {
    said(steps)
        .iter()
        .any(|event| matches!(event, DriveEvent::Notice { text } if text.contains(words)))
}

#[test]
fn th262_the_prompt_goes_after_the_agent_is_confirmed_and_is_never_a_command_of_opencode() {
    let mut thread = begun(Mode::Ask);
    assert_eq!(
        writes(&hears(&mut thread, INITIALIZED))[0]["method"],
        "session/new"
    );
    let sent = writes(&hears(&mut thread, NEW));
    assert_eq!(sent.len(), 1, "only the agent");
    assert_eq!(sent[0]["params"]["configId"], "mode");
    let sent = writes(&hears(&mut thread, BUILD));
    assert_eq!(sent[0]["method"], "session/prompt");
    assert_eq!(sent[0]["params"]["prompt"][0]["text"], "Message:");
}

#[test]
fn th262_a_version_that_was_not_measured_opens_no_session_in_ask() {
    let other = RECORDED
        .lines()
        .next()
        .expect("a line")
        .replace("2.7.0", "2.8.0");
    let mut thread = begun(Mode::Ask);
    let steps = thread.line(&other, &mut counter());
    assert!(says(&steps, "2.8.0"));
    assert_eq!(writes(&steps), Vec::<Value>::new());

    let mut thread = begun(Mode::FullAccess);
    let steps = thread.line(&other, &mut counter());
    assert_eq!(writes(&steps)[0]["method"], "session/new");
}

#[test]
fn th262_a_different_agent_stops_the_thread_with_no_prompt() {
    let mut thread = begun(Mode::Ask);
    hears(&mut thread, INITIALIZED);
    hears(&mut thread, NEW);
    let steps = hears(&mut thread, PLAN);
    assert!(says(&steps, "did not keep the permissions"));
    assert_eq!(writes(&steps), Vec::<Value>::new());
}

#[test]
fn th263_no_sign_in_keeps_the_prompt_for_the_person() {
    let mut thread = begun(Mode::Ask);
    hears(&mut thread, INITIALIZED);
    let steps = hears(&mut thread, NO_MODEL);
    assert!(says(&steps, "OpenCode is not signed in on this computer."));
    assert_eq!(
        thread.unsent().map(|prompt| prompt.text),
        Some("/hello".to_owned())
    );
}

#[test]
fn th262_a_tool_shows_one_time_with_its_command_also_after_a_restart_of_the_runner() {
    let mut thread = working();
    assert_eq!(said(&hears(&mut thread, NAMED)), Vec::<&DriveEvent>::new());
    let mut thread = Thread::restore(thread.saved(), None);
    let steps = hears(&mut thread, WITH_INPUT);
    let [DriveEvent::ToolCall { name, input, .. }] = said(&steps)[..] else {
        panic!("one call")
    };
    assert_eq!(name, "shell");
    assert!(input.contains("touch ran"));
    assert_eq!(
        said(&hears(&mut thread, WITH_INPUT)),
        Vec::<&DriveEvent>::new()
    );
    let steps = hears(&mut thread, REFUSED);
    assert!(matches!(
        said(&steps)[..],
        [DriveEvent::ToolOutput { failed: true, .. }]
    ));
}

#[test]
fn th262_a_tool_that_ends_with_no_input_still_shows() {
    let mut thread = working();
    hears(&mut thread, NAMED);
    let steps = hears(&mut thread, REFUSED);
    assert!(matches!(
        said(&steps)[..],
        [DriveEvent::ToolCall { .. }, DriveEvent::ToolOutput { .. }]
    ));
}
