//! A thread of Codex that continues a session of the computer (TH209, K10 Section 6.5): its
//! server resumes the named thread with `thread/resume` (TH10 Section 3). The profile of THR-041
//! was measured on `thread/start` only, so a resume in a folder that holds the folder of Anima,
//! in a mode of the sandbox of the folder, is refused before the program starts.

use std::path::{Path, PathBuf};

use agent_threads::drive::{KeptFolder, Mode, Program, Prompt};
use serde_json::{Value, json};

use crate::threads::runner::codex::{Codex, ResumeRefused};

const SESSION: &str = "019a7c2e-0000-7000-8000-00000000c0de";

fn lines(written: &[String]) -> Vec<Value> {
    written
        .iter()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect()
}

/// The folder of Anima in the home folder `/home/you`.
fn kept() -> KeptFolder {
    KeptFolder::new(PathBuf::from("/home/you/anima-daemon"), uuid::Uuid::nil())
}

/// A server of a thread in Ask in a folder that does not hold the folder of Anima.
fn resuming() -> Codex {
    Codex::new(PathBuf::from("/home/you/work"), Mode::Ask, None, None)
        .keeping(None)
        .resuming(Some(SESSION.to_owned()))
        .expect("a folder with no folder of Anima resumes")
}

/// A row of a thread of `program` in `folder`, in Ask, that continues `SESSION`.
fn continued(program: Program, folder: &Path) -> agent_threads::control::ThreadRow {
    let mut row = super::row(program);
    row.folder = folder.to_owned();
    row.mode = Mode::Ask;
    row.session = Some(SESSION.to_owned());
    row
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
    assert_eq!(resume["params"]["cwd"], "/home/you/work");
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
fn thr_041_a_resume_in_a_mode_of_the_folder_sandbox_in_a_folder_that_holds_anima_is_refused() {
    for mode in [Mode::Ask, Mode::AcceptEdits] {
        let refused = Codex::new(PathBuf::from("/home/you"), mode, None, None)
            .keeping(Some(kept()))
            .resuming(Some(SESSION.to_owned()));
        assert_eq!(refused.err(), Some(ResumeRefused), "{mode:?}");
    }
}

#[test]
fn thr_041_a_folder_kept_after_the_resume_ends_the_start_before_thread_resume() {
    let mut codex = Codex::new(PathBuf::from("/home/you"), Mode::Ask, None, None)
        .resuming(Some(SESSION.to_owned()))
        .expect("no folder kept yet")
        .keeping(Some(kept()));
    codex.begin();
    assert!(codex.reply(1, true, &json!({})).is_err());
}

#[test]
fn th209_a_resume_in_a_folder_with_no_folder_of_anima_sends_the_policy_of_its_mode() {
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
fn thr_041_a_start_of_the_hub_that_resumes_codex_where_anima_is_refused_and_claude_is_not() {
    let home = tempfile::tempdir().expect("a home folder");
    let home = std::fs::canonicalize(home.path()).expect("a real path");
    let daemon = home.join("anima-daemon");
    let work = home.join("work");
    std::fs::create_dir(&daemon).expect("the folder of Anima");
    std::fs::create_dir(&work).expect("a work folder");
    let codex_at_home = Codex::continuing(&continued(Program::Codex, &home), &daemon);
    assert_eq!(codex_at_home.err(), Some(ResumeRefused));
    let codex_at_work = Codex::continuing(&continued(Program::Codex, &work), &daemon);
    assert!(matches!(codex_at_work, Ok(Some(_))));
    let claude_at_home = Codex::continuing(&continued(Program::ClaudeCode, &home), &daemon);
    assert!(matches!(claude_at_home, Ok(None)));
    let mut full_access = continued(Program::Codex, &home);
    full_access.mode = Mode::FullAccess;
    assert!(matches!(
        Codex::continuing(&full_access, &daemon),
        Ok(Some(_))
    ));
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
    let mut codex = Codex::new(PathBuf::from("/w"), Mode::FullAccess, None, None)
        .resuming(None)
        .expect("no session");
    codex.begin();
    let started = lines(&codex.reply(1, true, &json!({})).expect("initialized"));
    assert_eq!(started[1]["method"], "thread/start");
}
