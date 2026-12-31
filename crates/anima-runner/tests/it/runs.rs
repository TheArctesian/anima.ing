//! K12 Sections 5.4, 7.1, 7.5 and 7.6: a run from `start` to `ended`, with the helpers of the
//! real program as the user of its slot.

use std::sync::Arc;

use anima_runner::supervisor::{
    Drive,
    life::{Ending, Prepared},
};
use anima_runner_channel::{
    message::{Cleaned, Code, RunState, from_runner::FromRunner},
    secret::Prompt,
};
use async_trait::async_trait;
use serde_json::json;
use tokio::sync::oneshot;

use crate::given::{self, RESTRICTED, RUN, SIGN_IN};

/// A drive that checks the home and then waits for a stop.
struct Waits;

#[async_trait]
impl Drive for Waits {
    async fn drive(
        &self,
        prepared: &Prepared,
        _: &Prompt,
        stopped: oneshot::Receiver<Code>,
    ) -> Ending {
        let login = std::fs::read(prepared.home.join(".codex/auth.json")).expect("the login file");
        assert_eq!(login, SIGN_IN);
        assert!(prepared.workspace.is_dir());
        let cause = stopped.await.ok();
        Ending {
            outcome: Code::new("stopped").expect("a code"),
            cause,
        }
    }
}

#[tokio::test]
async fn k12_7_6_a_run_ends_with_its_home_and_workspace_deleted() {
    given::clear_inheritable();
    let mut runner = given::runner_with(given::vendor(&[]), RESTRICTED);
    runner.next().await;
    runner.send(&given::start(RUN)).await;
    let FromRunner::State(preparing) = runner.next_frame().await else {
        panic!("preparing")
    };
    assert_eq!(preparing.state, RunState::Preparing);
    let FromRunner::State(running) = runner.next_frame().await else {
        panic!("running")
    };
    assert_eq!(running.state, RunState::Running);
    let FromRunner::Ended(ended) = runner.next_frame().await else {
        panic!("ended")
    };
    assert_eq!(ended.run.to_string(), RUN);
    assert_eq!(
        ended.result.cause.as_ref().map(Code::as_str),
        Some("step_failed"),
        "the catalogue has no recipe of the program"
    );
    let cleanup = &ended.result.cleanup;
    assert_eq!(
        (cleanup.home, cleanup.workspace, cleanup.sign_in),
        (Cleaned::Deleted, Cleaned::Deleted, Cleaned::Deleted)
    );
    assert_eq!(std::fs::read_dir(runner.runs()).expect("runs").count(), 0);
    assert_eq!(std::fs::read_dir(runner.work()).expect("work").count(), 0);
}

#[tokio::test]
async fn k12_7_5_a_stop_ends_the_run_with_its_reason_and_frees_the_slot() {
    given::clear_inheritable();
    let mut runner = given::runner(Arc::new(Waits), RESTRICTED);
    runner.next().await;
    runner.send(&given::start(RUN)).await;
    for state in [RunState::Preparing, RunState::Running] {
        let FromRunner::State(reported) = runner.next_frame().await else {
            panic!("a state")
        };
        assert_eq!(reported.state, state);
    }
    std::fs::write(runner.folder.path().join("drain"), b"").expect("request maintenance");
    runner
        .send(&given::start("0190a000-0000-7000-8000-0000000000b3"))
        .await;
    let FromRunner::State(refused) = runner.next_frame().await else {
        panic!("a new start during maintenance")
    };
    assert_eq!(refused.state, RunState::Refused);
    assert_eq!(refused.cause.as_ref().map(Code::as_str), Some("slots_full"));
    runner.send(&given::start(RUN)).await;
    let FromRunner::State(again) = runner.next_frame().await else {
        panic!("the state again")
    };
    assert_eq!(
        again.state,
        RunState::Running,
        "a second start changes nothing"
    );
    runner
        .send(&json!({"type": "stop", "run": RUN, "reason": "operator"}))
        .await;
    let FromRunner::Ended(ended) = runner.next_frame().await else {
        panic!("ended")
    };
    assert_eq!(ended.result.outcome.as_str(), "stopped");
    assert_eq!(
        ended.result.cause.as_ref().map(Code::as_str),
        Some("operator")
    );
    assert_eq!(std::fs::read_dir(runner.runs()).expect("runs").count(), 0);
}

#[tokio::test]
async fn k12_5_4_a_start_over_the_slots_is_refused_with_slots_full() {
    given::clear_inheritable();
    let mut runner = given::runner(Arc::new(Waits), RESTRICTED);
    runner.next().await;
    let runs = [
        "0190a000-0000-7000-8000-0000000000b1",
        "0190a000-0000-7000-8000-0000000000b2",
    ];
    for run in runs {
        runner.send(&given::start(run)).await;
        for _ in 0..2 {
            assert!(matches!(runner.next_frame().await, FromRunner::State(_)));
        }
    }
    runner
        .send(&given::start("0190a000-0000-7000-8000-0000000000b3"))
        .await;
    let FromRunner::State(refused) = runner.next_frame().await else {
        panic!("a state")
    };
    assert_eq!(refused.state, RunState::Refused);
    assert_eq!(refused.cause.as_ref().map(Code::as_str), Some("slots_full"));
    runner
        .send(&json!({"type": "forgetSignIn", "account": given::ACCOUNT, "copy": 7}))
        .await;
    for _ in runs {
        let FromRunner::Ended(ended) = runner.next_frame().await else {
            panic!("ended")
        };
        assert_eq!(
            ended.result.cause.as_ref().map(Code::as_str),
            Some("sign_in_removed")
        );
    }
}

#[tokio::test]
async fn k12_7_5_a_stop_of_the_container_stops_each_run_with_update() {
    given::clear_inheritable();
    let mut runner = given::runner(Arc::new(Waits), RESTRICTED);
    runner.next().await;
    runner.send(&given::start(RUN)).await;
    for _ in 0..2 {
        runner.next_frame().await;
    }
    runner.stop.send_replace(true);
    let FromRunner::Ended(ended) = runner.next_frame().await else {
        panic!("ended")
    };
    assert_eq!(
        ended.result.cause.as_ref().map(Code::as_str),
        Some("update")
    );
}
