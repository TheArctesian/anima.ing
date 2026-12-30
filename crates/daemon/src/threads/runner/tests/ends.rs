//! How the program of a thread ended, in one word (THR-296, task TH235).

use agent_threads::control::{
    Change,
    ProgramEnd::{Asked, Error, Finished, Killed},
};

use agent_threads::drive::Program;

use super::{
    super::thread::{Step, Thread},
    counter, held_claude,
    rows::row,
};
use crate::runtime::thread_content::content;

#[test]
fn thr_296_the_end_of_a_program_is_one_word_and_a_request_to_end_it_comes_first() {
    let cases = [
        ((Some(0), None), Some(Finished)),
        ((Some(1), None), Some(Error)),
        ((None, Some(9)), Some(Killed)),
        ((None, None), None),
    ];
    for ((code, signal), expected) in cases {
        let mut thread = held_claude();
        let steps = thread.exited(code, signal);
        assert_eq!(thread.row.end, expected);
        assert!(steps.iter().any(|step| matches!(
            step, Step::Change(Change::State { row, .. }) if row.end == expected
        )));
        let mut stopped = held_claude();
        stopped.end_asked();
        stopped.exited(code, signal);
        assert_eq!(stopped.row.end, Some(Asked));
    }
    let mut silent = held_claude();
    silent.ended_because("It said nothing.".to_owned());
    assert_eq!(silent.row.end, Some(Error));
    let mut lost = held_claude();
    lost.lost();
    assert_eq!(lost.row.end, None);
}

#[test]
fn thr_296_the_runner_that_ends_a_program_that_cannot_work_names_an_error() {
    let refused = r#"{"jsonrpc":"2.0","id":"grok-initialize","error":{"code":-1}}"#;
    let mut failed = Thread::new(row(Program::Grok), None, None);
    failed.begin("hello");
    failed.line(refused, &mut counter());
    failed.exited(None, Some(15));
    assert_eq!(failed.row.end, Some(Error));
    let mut asked = Thread::new(row(Program::Grok), None, None);
    asked.begin("hello");
    asked.interrupt();
    asked.exited(None, Some(15));
    assert_eq!(
        asked.row.end,
        Some(Asked),
        "a person stopped it before it was ready"
    );
}

#[test]
fn thr_296_the_hub_gets_the_word_of_the_end_and_not_its_text() {
    let mut thread = held_claude();
    let steps = thread.ended_because("SECRET-MARKER".to_owned());
    let sent: Vec<_> = steps
        .into_iter()
        .filter_map(|step| match step {
            Step::Change(change @ Change::State { .. }) => content(change),
            _ => None,
        })
        .collect();
    let end = serde_json::json!({"change": "state", "state": "stopped", "end": "error"});
    assert_eq!(sent, [end]);
}
