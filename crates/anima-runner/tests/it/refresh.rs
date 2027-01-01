//! K12 Section 8.2 (task TH218): the supervisor reads the login file of a living run and sends
//! `refresh` once for each change, with the revision that the run holds after each `kept` answer,
//! at the end of the run too (marked `last`, after the answer to the refresh before it), and no
//! more after the hub answers `refused` or forgets the copy. A file that a hostile run replaced with a link is never sent.

use std::{os::unix::fs::symlink, sync::Arc};

use anima_runner::supervisor::{
    Drive,
    life::{Ending, Prepared},
};
use anima_runner_channel::{
    message::{Code, RunState, from_runner::FromRunner},
    secret::Prompt,
};
use async_trait::async_trait;
use serde_json::json;
use tokio::sync::oneshot;

use crate::given::{self, REFRESH_EVERY, RESTRICTED, RUN, Runner};

const FIRST: &[u8] = b"{\"tokens\":\"refreshed-once\"}";
const LAST: &[u8] = b"{\"tokens\":\"refreshed-at-the-end\"}";

/// What the program does to its login file.
enum Change {
    /// Writes [`FIRST`], waits for the stop, then writes [`LAST`].
    Twice,
    /// Puts a link to a file elsewhere in the place of the login file.
    Link(std::path::PathBuf),
    /// Expects the login file of an API key, then writes [`FIRST`] in its place.
    Key(serde_json::Value),
}

struct Writes(Change);

fn write(file: &std::path::Path, bytes: &[u8]) {
    std::fs::write(file, bytes).expect("the program writes its login file");
}

#[async_trait]
impl Drive for Writes {
    async fn drive(
        &self,
        prepared: &Prepared,
        _: &Prompt,
        stopped: oneshot::Receiver<Code>,
    ) -> Ending {
        let login = prepared.home.join(".codex/auth.json");
        match &self.0 {
            Change::Twice => write(&login, FIRST),
            Change::Key(expected) => {
                let file = std::fs::read(&login).expect("a login file");
                let held: serde_json::Value = serde_json::from_slice(&file).expect("one object");
                assert_eq!(&held, expected);
                write(&login, FIRST);
            }
            Change::Link(target) => {
                std::fs::remove_file(&login).expect("removed");
                symlink(target, &login).expect("a link");
            }
        }
        let cause = stopped.await.ok();
        if matches!(self.0, Change::Twice) {
            write(&login, LAST);
        }
        Ending {
            outcome: Code::new("stopped").expect("a code"),
            cause,
        }
    }
}

async fn running(change: Change) -> Runner {
    running_with(change, given::start(RUN)).await
}

async fn running_with(change: Change, start: serde_json::Value) -> Runner {
    given::clear_inheritable();
    let mut runner = given::runner(Arc::new(Writes(change)), RESTRICTED);
    runner.next().await;
    runner.send(&start).await;
    for state in [RunState::Preparing, RunState::Running] {
        let FromRunner::State(reported) = runner.next_frame().await else {
            panic!("a state")
        };
        assert_eq!(reported.state, state);
    }
    runner
}

async fn stop(runner: &mut Runner) {
    runner
        .send(&json!({"type": "stop", "run": RUN, "reason": "operator"}))
        .await;
}

#[tokio::test]
async fn th218_two_kept_refreshes_of_one_run_go_in_order_each_with_the_revision_it_holds() {
    let mut runner = running(Change::Twice).await;
    let FromRunner::Refresh(first) = runner.next_frame().await else {
        panic!("a refresh while the run lives")
    };
    assert_eq!((first.run.to_string().as_str(), first.copy), (RUN, 7));
    assert_eq!(first.sign_in.expose(), FIRST);
    assert!(!first.last);
    runner
        .send(&json!({"type": "refreshAck", "run": RUN, "outcome": "kept", "copy": 8}))
        .await;
    tokio::time::sleep(REFRESH_EVERY * 3).await;
    stop(&mut runner).await;
    let FromRunner::Refresh(last) = runner.next_frame().await else {
        panic!("a refresh at the end, and none for bytes that did not change")
    };
    assert_eq!(
        (last.copy, last.last),
        (8, true),
        "the revision of the kept refresh"
    );
    assert_eq!(last.sign_in.expose(), LAST);
    assert!(matches!(runner.next_frame().await, FromRunner::Ended(_)));
}

#[tokio::test]
async fn th218_the_read_at_the_end_waits_for_the_answer_to_the_refresh_before_it() {
    let mut runner = running(Change::Twice).await;
    assert!(matches!(runner.next_frame().await, FromRunner::Refresh(_)));
    stop(&mut runner).await;
    tokio::time::sleep(REFRESH_EVERY * 3).await;
    runner
        .send(&json!({"type": "refreshAck", "run": RUN, "outcome": "kept", "copy": 12}))
        .await;
    let FromRunner::Refresh(last) = runner.next_frame().await else {
        panic!("the refresh at the end, after the answer")
    };
    assert_eq!((last.copy, last.last), (12, true));
    assert!(matches!(runner.next_frame().await, FromRunner::Ended(_)));
}

#[tokio::test]
async fn th218_after_refused_the_run_sends_no_refresh() {
    let mut runner = running(Change::Twice).await;
    assert!(matches!(runner.next_frame().await, FromRunner::Refresh(_)));
    runner
        .send(&json!({"type": "refreshAck", "run": RUN, "outcome": "refused"}))
        .await;
    stop(&mut runner).await;
    assert!(
        matches!(runner.next_frame().await, FromRunner::Ended(_)),
        "no refresh of the file that changed at the end"
    );
}

#[tokio::test]
async fn th218_after_forget_sign_in_the_run_ends_and_sends_no_refresh() {
    let mut runner = running(Change::Twice).await;
    assert!(matches!(runner.next_frame().await, FromRunner::Refresh(_)));
    runner
        .send(&json!({"type": "forgetSignIn", "account": given::ACCOUNT, "copy": 7}))
        .await;
    let FromRunner::Ended(ended) = runner.next_frame().await else {
        panic!("ended, with no refresh")
    };
    assert_eq!(
        ended.result.cause.as_ref().map(Code::as_str),
        Some("sign_in_removed")
    );
}

#[tokio::test]
async fn th218_a_link_in_the_place_of_the_login_file_is_never_sent() {
    let elsewhere = tempfile::tempdir().expect("a folder");
    let target = elsewhere.path().join("taken.json");
    std::fs::write(&target, b"{\"taken\":1}").expect("written");
    let mut runner = running(Change::Link(target)).await;
    tokio::time::sleep(REFRESH_EVERY * 5).await;
    stop(&mut runner).await;
    assert!(
        matches!(runner.next_frame().await, FromRunner::Ended(_)),
        "no refresh"
    );
}

#[tokio::test]
async fn thr_344_codex_gets_its_key_in_its_login_file_and_a_key_is_never_refreshed() {
    use base64::Engine as _;
    let mut start = given::start(RUN);
    start["signIn"]["form"] = json!("api_key");
    start["signIn"]["bytes"] =
        json!(base64::engine::general_purpose::STANDARD.encode("zq-fake-key"));
    let expected = json!({"auth_mode": "apikey", "OPENAI_API_KEY": "zq-fake-key"});
    let mut runner = running_with(Change::Key(expected), start).await;
    tokio::time::sleep(REFRESH_EVERY * 3).await;
    stop(&mut runner).await;
    let FromRunner::Ended(ended) = runner.next_frame().await else {
        panic!("the end, with no refresh before it")
    };
    assert_eq!(ended.result.outcome.as_str(), "stopped");
}
