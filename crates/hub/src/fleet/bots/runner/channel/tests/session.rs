use std::time::Duration;

use anima_runner_channel::message::{FromHub, StopReason};
use serde_json::json;
use tokio::sync::mpsc;
use uuid::Uuid;

use super::{
    super::{Link, Unavailable, record::RunnerState, session::Ending},
    given::{self, Peer},
};

#[tokio::test(start_paused = true)]
async fn k12_5_3_ready_makes_the_runner_ready_and_records_when_it_was_seen() {
    let mut peer = Peer::admitted().await;
    peer.send(&given::ready(&[])).await;
    peer.settle().await;
    let view = peer.link.view();
    assert_eq!(view.state, RunnerState::Ready);
    assert_eq!(view.version.as_deref(), Some("0.9.3"));
    assert_eq!(
        view.seen_at,
        Some(crate::clock::Clock::now(peer.clock.as_ref()))
    );
}

#[tokio::test(start_paused = true)]
async fn k12_4_4_a_ping_gets_a_pong() {
    let mut peer = Peer::admitted().await;
    peer.send(&json!({"type": "ping"})).await;
    assert!(matches!(peer.receive().await, Some(FromHub::Pong)));
}

#[tokio::test(start_paused = true)]
async fn k12_4_4_the_hub_pings_after_15_seconds_and_ends_a_silent_channel_at_45() {
    let mut peer = Peer::admitted().await;
    peer.send(&given::ready(&[])).await;
    let started = tokio::time::Instant::now();
    assert!(matches!(peer.receive().await, Some(FromHub::Ping)));
    assert_eq!(started.elapsed(), Duration::from_secs(15));
    while peer.receive().await.is_some() {}
    assert_eq!(started.elapsed(), Duration::from_secs(45));
    let link = peer.link.clone();
    assert_eq!(peer.ended().await, Ending::Silent);
    assert_eq!(link.view().state, RunnerState::Down);
}

#[tokio::test(start_paused = true)]
async fn k12_4_3_a_second_hello_or_an_unknown_type_ends_the_channel() {
    let mut peer = Peer::admitted().await;
    peer.send(
        &json!({"type": "hello", "proof": "", "nonce": "", "protocol": 1, "runnerVersion": "1"}),
    )
    .await;
    assert_eq!(peer.ended().await, Ending::Malformed);
    let mut peer = Peer::admitted().await;
    peer.send(&json!({"type": "exec", "command": "id"})).await;
    assert_eq!(peer.ended().await, Ending::Malformed);
}

#[tokio::test(start_paused = true)]
async fn k12_4_3_a_frame_over_its_limit_ends_the_channel() {
    let mut peer = Peer::admitted().await;
    peer.send(
        &json!({"type": "state", "run": given::RUN, "state": "running", "pad": "x".repeat(2048)}),
    )
    .await;
    assert_eq!(peer.ended().await, Ending::Malformed);
}

#[tokio::test(start_paused = true)]
async fn k12_4_3_a_newer_runner_ends_the_channel_before_it() {
    let mut peer = Peer::admitted().await;
    peer.send(&given::ready(&[])).await;
    peer.settle().await;
    drop(peer.replace.take());
    let link = peer.link.clone();
    assert_eq!(peer.ended().await, Ending::Replaced);
    assert_eq!(
        link.view().state,
        RunnerState::Ready,
        "the newer runner keeps the record"
    );
}

#[tokio::test(start_paused = true)]
async fn k12_4_4_the_end_of_the_channel_leaves_no_queue() {
    let peer = Peer::admitted().await;
    let link = peer.link.clone();
    drop(peer.end);
    assert_eq!(peer.served.await.expect("joined"), Ending::Closed);
    assert_eq!(
        link.stop(Uuid::nil(), StopReason::Operator),
        Err(Unavailable::NoChannel)
    );
}

#[test]
fn section_6_15_3_a_full_queue_to_the_runner_is_unavailable() {
    let link = Link::absent();
    assert_eq!(
        link.install(Uuid::nil(), anima_runner_channel::message::Program::Codex),
        Err(Unavailable::NoChannel)
    );
    let (sender, _receiver) = mpsc::channel(1);
    *link.outbound() = Some(sender);
    assert_eq!(link.stop(Uuid::nil(), StopReason::Operator), Ok(()));
    assert_eq!(
        link.stop(Uuid::nil(), StopReason::Operator),
        Err(Unavailable::Full)
    );
}
