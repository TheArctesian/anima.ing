//! A thread of Codex that continues a session of the computer (TH209, K10 Section 6.5): its
//! server resumes the named thread with `thread/resume` (TH10 Section 3) and never counts on the
//! profile of THR-041, which was measured on `thread/start` only.

use std::path::PathBuf;

use agent_threads::drive::{KeptFolder, Mode, Prompt};
use serde_json::{Value, json};

use crate::threads::runner::codex::Codex;

const SESSION: &str = "019a7c2e-0000-7000-8000-00000000c0de";

fn lines(written: &[String]) -> Vec<Value> {
    written
        .iter()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect()
}

/// A server of a thread in Ask in the home folder that holds the folder of Anima.
fn resuming() -> Codex {
    let kept = KeptFolder::new(PathBuf::from("/home/you/anima-daemon"), uuid::Uuid::nil());
    Codex::new(PathBuf::from("/home/you"), Mode::Ask, None, None)
        .keeping(Some(kept))
        .resuming(Some(SESSION.to_owned()))
}

#[test]
fn th209_codex_resumes_the_named_thread_and_not_a_new_one() {
    let mut codex = resuming();
    codex.prompt(&Prompt::plain("go on"));
    codex.begin();
    let started = lines(&codex.reply(1, true, &json!({})).expect("initialized"));
    let methods: Vec<&str> = started
        .iter()
        .filter_map(|line| line["method"].as_str())
        .collect();
    assert!(methods.contains(&"thread/resume"), "{methods:?}");
    assert!(!methods.contains(&"thread/start"), "{methods:?}");
    let resume = started
        .iter()
        .find(|line| line["method"] == "thread/resume")
        .expect("the resume");
    assert_eq!(resume["params"]["threadId"], SESSION);
    assert_eq!(resume["params"]["cwd"], "/home/you");
    let id = resume["id"].as_i64().expect("an id");
    let turn = lines(
        &codex
            .reply(id, true, &json!({"thread": {"id": SESSION}}))
            .expect("the thread"),
    );
    assert_eq!(turn[0]["method"], "turn/start");
    assert_eq!(turn[0]["params"]["threadId"], SESSION);
    assert_eq!(codex.thread.as_deref(), Some(SESSION));
}

#[test]
fn th209_a_resumed_codex_thread_sends_the_policy_of_its_mode_with_each_turn() {
    let mut codex = resuming();
    assert!(!codex.changed().keeps, "no profile on `thread/resume`");
    codex.begin();
    codex.reply(1, true, &json!({})).expect("initialized");
    codex
        .reply(2, true, &json!({"thread": {"id": SESSION}}))
        .expect("the thread");
    codex.change(None, None, Some(Mode::Ask));
    let turn = lines(&codex.prompt(&Prompt::plain("go on")));
    assert_eq!(turn[0]["params"]["sandboxPolicy"]["type"], "workspaceWrite");
}

#[test]
fn th209_codex_that_answers_with_a_different_thread_ends_the_start() {
    let mut codex = resuming();
    codex.begin();
    codex.reply(1, true, &json!({})).expect("initialized");
    let refused = codex.reply(2, true, &json!({"thread": {"id": "some-other-thread"}}));
    assert!(refused.is_err());
    assert_eq!(codex.thread, None);
}

#[test]
fn th209_a_server_with_no_session_still_starts_a_new_thread() {
    let mut codex = Codex::new(PathBuf::from("/w"), Mode::FullAccess, None, None).resuming(None);
    codex.begin();
    let started = lines(&codex.reply(1, true, &json!({})).expect("initialized"));
    assert_eq!(started[1]["method"], "thread/start");
}
