//! GitHub Copilot in the runner (TH261), with the recorded lines of Copilot 1.0.129.

use agent_threads::control::Change;
use agent_threads::drive::{DriveEvent, Mode, Program};
use serde_json::{Value, json};

use super::{counter, row, writes};
use crate::threads::runner::thread::{Step, Thread};

const RECORDED: &str =
    include_str!("../../../../../../agent-threads/src/drive/tests/fixtures/copilot-setup.jsonl");
const SIGNED_OUT: usize = 0;
const NEW: usize = 1;
const OFF: usize = 2;
const ON: usize = 3;
const NOW_ON: usize = 4;
const AUTOPILOT: usize = 5;

fn hears(thread: &mut Thread, line: usize) -> Vec<Step> {
    let line = RECORDED.lines().nth(line).expect("a recorded line");
    thread.line(line, &mut counter())
}

/// A thread that asked for its session.
fn opened(mode: Mode) -> Thread {
    let mut row = row(Program::Copilot);
    row.mode = mode;
    let mut thread = Thread::new(row, None, None);
    thread.begin("hello");
    let steps = thread.line(
        &json!({"jsonrpc":"2.0","id":"copilot-initialize","result":{"protocolVersion":1}})
            .to_string(),
        &mut counter(),
    );
    assert_eq!(writes(&steps)[0]["method"], "session/new");
    thread
}

fn sends_prompt(steps: &[Step]) -> bool {
    writes(steps)
        .iter()
        .any(|line| line["method"] == "session/prompt")
}

fn says(steps: &[Step], words: &str) -> bool {
    steps.iter().any(|step| {
        matches!(step, Step::Change(Change::Said { event: DriveEvent::Notice { text }, .. })
            if text.contains(words))
    })
}

#[test]
fn th261_no_prompt_goes_before_copilot_confirmed_the_mode() {
    for (mode, value, confirmed) in [(Mode::Ask, "off", OFF), (Mode::FullAccess, "on", ON)] {
        let mut thread = opened(mode);
        let steps = hears(&mut thread, NEW);
        let sent = writes(&steps);
        assert_eq!(sent.len(), 1, "only the mode");
        assert_eq!(sent[0]["params"]["configId"], "allow_all");
        assert_eq!(sent[0]["params"]["value"], value);
        assert!(sends_prompt(&hears(&mut thread, confirmed)));
    }
}

#[test]
fn th261_a_different_confirmed_mode_stops_the_thread_with_no_prompt() {
    let mut thread = opened(Mode::Ask);
    hears(&mut thread, NEW);
    let steps = hears(&mut thread, ON);
    assert!(!sends_prompt(&steps));
    assert!(says(&steps, "did not keep the permissions"));
}

#[test]
fn th261_a_thread_in_ask_stops_when_copilot_leaves_ask() {
    for left in [NOW_ON, AUTOPILOT] {
        let mut thread = opened(Mode::Ask);
        hears(&mut thread, NEW);
        hears(&mut thread, OFF);
        // The record holds what Copilot confirmed, so a restart of the runner still checks it.
        let mut thread = Thread::restore(thread.saved(), None);
        assert!(says(
            &hears(&mut thread, left),
            "did not keep the permissions"
        ));
    }
}

#[test]
fn th263_no_sign_in_keeps_the_prompt_for_the_person() {
    let mut thread = opened(Mode::Ask);
    let steps = hears(&mut thread, SIGNED_OUT);
    assert!(says(
        &steps,
        "GitHub Copilot is not signed in on this computer."
    ));
    assert!(steps.contains(&Step::SignedOut) && thread.row.signed_out);
    assert_eq!(
        thread.unsent().map(|prompt| prompt.text),
        Some("hello".to_owned())
    );
    assert_eq!(writes(&steps), Vec::<Value>::new());
}

#[test]
fn thr357_hooks_that_came_after_the_start_stop_the_thread_before_its_prompt() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut row = row(Program::Copilot);
    row.mode = Mode::Ask;
    row.folder = folder.path().to_owned();
    let mut thread = Thread::new(row, None, None);
    thread.begin("hello");
    thread.line(
        &json!({"jsonrpc":"2.0","id":"copilot-initialize","result":{"protocolVersion":1}})
            .to_string(),
        &mut counter(),
    );
    let hooks = folder.path().join(".github/hooks");
    std::fs::create_dir_all(&hooks).expect("a folder");
    std::fs::write(hooks.join("a.json"), "{}").expect("a file");
    let steps = hears(&mut thread, NEW);
    assert!(says(&steps, "hooks for GitHub Copilot"));
    assert_eq!(writes(&steps), Vec::<Value>::new());
}

#[test]
fn th261_a_model_answer_that_does_not_confirm_the_mode_sends_no_prompt() {
    let mut row = row(Program::Copilot);
    row.mode = Mode::Ask;
    row.model = Some("fake-model".into());
    let mut thread = Thread::new(row, None, None);
    thread.begin("hello");
    let says_id = |thread: &mut Thread, id: &str, result: &Value| {
        let line = json!({"jsonrpc":"2.0","id":id,"result":result}).to_string();
        thread.line(&line, &mut counter())
    };
    says_id(
        &mut thread,
        "copilot-initialize",
        &json!({"protocolVersion":1}),
    );
    hears(&mut thread, NEW);
    let steps = hears(&mut thread, OFF);
    assert_eq!(writes(&steps)[0]["params"]["configId"], "model");
    let steps = says_id(&mut thread, "copilot-model", &json!({}));
    assert!(!sends_prompt(&steps) && says(&steps, "did not keep the permissions"));
}
