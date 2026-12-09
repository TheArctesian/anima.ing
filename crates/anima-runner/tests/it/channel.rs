//! K12 Sections 4.4 and 5: what the runner sends and answers on a live channel.

use std::time::Duration;

use anima_runner::supervisor::{Close, Surroundings, UNKNOWN};
use anima_runner_channel::message::{
    Code, Egress, InstallOutcome, RunState, from_runner::FromRunner,
};
use serde_json::json;

use crate::given::{self, RESTRICTED, RUN};

#[tokio::test]
async fn k12_5_3_the_first_frame_is_ready_with_the_slots_and_the_egress() {
    let mut runner = given::runner_with(given::vendor(&[]), RESTRICTED);
    let FromRunner::Ready(ready) = runner.next().await else {
        panic!("ready first")
    };
    assert_eq!(
        (ready.slots, ready.egress, ready.protocol),
        (2, Egress::Restricted, 1)
    );
    assert_eq!(ready.limits, RESTRICTED.limits);
    assert!(ready.catalogue.is_empty() && ready.installed.is_empty() && ready.runs.is_empty());
}

#[tokio::test]
async fn k12_4_4_a_ping_gets_a_pong_and_a_command_is_refused_with_no_process() {
    let mut runner = given::runner_with(given::vendor(&[]), RESTRICTED);
    runner.next().await;
    runner.send(&json!({"type": "ping"})).await;
    assert!(matches!(runner.next_frame().await, FromRunner::Pong));
    let id = "0190a000-0000-7000-8000-0000000000c1";
    runner
        .send(&json!({"type": "command", "run": RUN, "id": id, "payload": {"kind": "prompt"}}))
        .await;
    let FromRunner::CommandResult(result) = runner.next_frame().await else {
        panic!("a command result")
    };
    assert_eq!(
        (result.id.to_string().as_str(), result.outcome.as_str()),
        (id, "refused")
    );
    let git = json!({"kind": "git", "token": "ghs_renewed", "expiresAt": "2026-12-09T13:00:00Z"});
    runner
        .send(&json!({"type": "command", "run": RUN, "id": id, "payload": git}))
        .await;
    let FromRunner::CommandResult(result) = runner.next_frame().await else {
        panic!("a command result")
    };
    assert_eq!(
        (
            result.outcome.as_str(),
            result.cause.as_ref().map(Code::as_str)
        ),
        ("refused", Some("thread_unknown")),
        "a new token for a run that the runner does not hold"
    );
}

#[tokio::test]
async fn k12_2_4_an_open_egress_and_a_small_slice_refuse_each_start() {
    let open = Surroundings {
        egress: Egress::Open,
        ..RESTRICTED
    };
    for (surroundings, cause) in [(open, "egress_open"), (UNKNOWN, "too_small")] {
        let mut runner = given::runner_with(given::vendor(&[]), surroundings);
        runner.next().await;
        runner.send(&given::start(RUN)).await;
        let FromRunner::State(state) = runner.next_frame().await else {
            panic!("a state")
        };
        assert_eq!(state.state, RunState::Refused);
        assert_eq!(state.cause.as_ref().map(Code::as_str), Some(cause));
        assert_eq!(
            std::fs::read_dir(runner.runs()).expect("runs").count(),
            0,
            "no home"
        );
    }
}

#[tokio::test]
async fn k12_6_an_install_with_no_recipe_fails_with_its_cause() {
    let mut runner = given::runner_with(given::vendor(&[]), RESTRICTED);
    runner.next().await;
    let request = "0190a000-0000-7000-8000-0000000000d1";
    runner
        .send(&json!({"type": "install", "request": request, "program": "claude_code"}))
        .await;
    let FromRunner::Installed(installed) = runner.next_frame().await else {
        panic!("installed")
    };
    assert_eq!(installed.outcome, InstallOutcome::Failed);
    assert_eq!(
        installed.cause.as_ref().map(Code::as_str),
        Some("no_recipe")
    );
}

#[tokio::test]
async fn k12_4_3_a_second_hello_closes_the_channel_as_malformed() {
    let mut runner = given::runner_with(given::vendor(&[]), RESTRICTED);
    runner.next().await;
    runner.send(&json!({"type": "hello", "protocol": 1, "challenge": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="})).await;
    assert_eq!(runner.served.await.expect("served"), Close::Malformed);
}

#[tokio::test]
async fn k12_4_3_a_frame_over_its_limit_closes_the_channel() {
    let mut runner = given::runner_with(given::vendor(&[]), RESTRICTED);
    runner.next().await;
    let padding = "x".repeat(2048);
    runner
        .send(&json!({"type": "stop", "run": RUN, "reason": "operator", "padding": padding}))
        .await;
    assert_eq!(runner.served.await.expect("served"), Close::Malformed);
}

#[tokio::test(start_paused = true)]
async fn k12_4_4_forty_five_seconds_of_silence_end_the_channel() {
    let mut runner = given::runner_with(given::vendor(&[]), RESTRICTED);
    runner.next().await;
    let served = tokio::time::timeout(Duration::from_secs(120), &mut runner.served).await;
    assert_eq!(
        served.expect("ended in time").expect("served"),
        Close::Silent
    );
}
