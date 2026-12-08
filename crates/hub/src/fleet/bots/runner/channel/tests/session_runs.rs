use anima_runner_channel::message::{FromHub, StopReason};
use chrono::TimeDelta;
use serde_json::json;
use uuid::Uuid;

use super::{
    super::{RunReport, Unavailable},
    given::{self, Peer},
};
use crate::fleet::events::process_log::tests::capture::capture_log;

/// The next frame from the hub that is not a ping.
async fn next(peer: &mut Peer) -> Option<FromHub> {
    loop {
        match peer.receive().await {
            Some(FromHub::Ping) => {}
            other => return other,
        }
    }
}

#[tokio::test(start_paused = true)]
async fn k12_4_4_the_hub_stops_a_run_of_the_first_ready_that_it_did_not_start() {
    let mut peer = Peer::admitted().await;
    peer.send(&given::ready(&[(given::OTHER_RUN, "running")]))
        .await;
    let Some(FromHub::Stop(stop)) = next(&mut peer).await else {
        panic!("a stop");
    };
    assert_eq!(stop.run.to_string(), given::OTHER_RUN);
    assert_eq!(stop.reason, StopReason::Expired);
}

#[tokio::test(start_paused = true)]
async fn k12_4_4_a_run_that_the_runner_no_longer_lists_is_lost() {
    let mut peer = Peer::admitted().await;
    let mut reports = peer
        .link
        .start(given::start_frame(given::RUN))
        .expect("started");
    assert!(matches!(next(&mut peer).await, Some(FromHub::Start(_))));
    peer.send(&given::ready(&[])).await;
    assert!(matches!(reports.recv().await, Some(RunReport::Lost)));
}

#[tokio::test(start_paused = true)]
async fn k12_5_2_ten_frames_of_unknown_runs_in_one_minute_end_the_channel() {
    let mut peer = Peer::admitted().await;
    let state = json!({"type": "state", "run": given::OTHER_RUN, "state": "running"});
    for _ in 0..9 {
        peer.send(&state).await;
    }
    peer.settle().await;
    assert!(!peer.served.is_finished(), "nine are dropped and counted");
    peer.clock.advance(TimeDelta::minutes(1));
    for _ in 0..9 {
        peer.send(&state).await;
    }
    peer.settle().await;
    assert!(!peer.served.is_finished(), "the count is of one minute");
    peer.send(&state).await;
    assert_eq!(peer.ended().await, super::super::session::Ending::Malformed);
}

#[tokio::test(start_paused = true)]
async fn k12_5_4_a_start_reaches_the_runner_and_its_reports_come_back() {
    let mut peer = Peer::admitted().await;
    let mut reports = peer
        .link
        .start(given::start_frame(given::RUN))
        .expect("started");
    let Some(FromHub::Start(start)) = next(&mut peer).await else {
        panic!("a start");
    };
    assert_eq!(start.sign_in.bytes.expose(), given::SIGN_IN);
    assert_eq!(start.git.expect("git").token.expose(), given::GIT_TOKEN);
    peer.send(&json!({"type": "state", "run": given::RUN, "state": "running"}))
        .await;
    assert!(matches!(reports.recv().await, Some(RunReport::State(_))));
    let cleanup = json!({"home": "deleted", "workspace": "deleted", "signIn": "deleted"});
    let result = json!({"outcome": "succeeded", "seconds": 3, "cleanup": cleanup});
    peer.send(&json!({"type": "ended", "run": given::RUN, "result": result}))
        .await;
    assert!(matches!(reports.recv().await, Some(RunReport::Ended(_))));
    assert!(reports.recv().await.is_none(), "an ended run has no feed");
}

#[tokio::test(start_paused = true)]
async fn k12_5_4_a_second_start_of_one_run_is_refused() {
    let peer = Peer::admitted().await;
    let _reports = peer
        .link
        .start(given::start_frame(given::RUN))
        .expect("started");
    assert_eq!(
        peer.link.start(given::start_frame(given::RUN)).err(),
        Some(Unavailable::Started)
    );
}

fn refresh(copy: u64, program: &str) -> serde_json::Value {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    json!({"type": "refresh", "run": given::RUN, "program": program, "copy": copy, "signIn": STANDARD.encode(b"{\"new\":1}")})
}

#[tokio::test(start_paused = true)]
async fn k12_8_2_a_refresh_passes_for_its_program_and_revision_once_in_four_minutes() {
    let mut peer = Peer::admitted().await;
    let mut reports = peer
        .link
        .start(given::start_frame(given::RUN))
        .expect("started");
    next(&mut peer).await;
    for wrong in [refresh(6, "codex"), refresh(7, "claude_code")] {
        peer.send(&wrong).await;
        let Some(FromHub::RefreshAck(ack)) = next(&mut peer).await else {
            panic!("an answer");
        };
        assert_eq!(
            ack.outcome,
            anima_runner_channel::message::RefreshOutcome::Refused
        );
    }
    peer.send(&refresh(7, "codex")).await;
    let Some(RunReport::Refresh(passed)) = reports.recv().await else {
        panic!("a refresh");
    };
    assert_eq!(passed.sign_in.expose(), b"{\"new\":1}");
    peer.send(&refresh(7, "codex")).await;
    assert!(
        matches!(next(&mut peer).await, Some(FromHub::RefreshAck(_))),
        "too soon"
    );
    peer.clock.advance(TimeDelta::minutes(4));
    peer.send(&refresh(7, "codex")).await;
    assert!(matches!(reports.recv().await, Some(RunReport::Refresh(_))));
}

#[tokio::test(start_paused = true)]
async fn k12_7_4_a_command_result_goes_to_the_run_of_its_command() {
    let mut peer = Peer::admitted().await;
    let mut reports = peer
        .link
        .start(given::start_frame(given::RUN))
        .expect("started");
    next(&mut peer).await;
    let command = Uuid::now_v7();
    let delivered =
        json!({"type": "command", "run": given::RUN, "id": command, "payload": {"action": "stop"}});
    let Ok(FromHub::Command(delivered)) = anima_runner_channel::message::decode_from_hub(
        &serde_json::to_vec(&delivered).expect("json"),
    ) else {
        panic!("a command");
    };
    peer.link.command(delivered).expect("sent");
    assert!(matches!(next(&mut peer).await, Some(FromHub::Command(_))));
    peer.send(&json!({"type": "commandResult", "id": command, "outcome": "accepted"}))
        .await;
    assert!(matches!(
        reports.recv().await,
        Some(RunReport::CommandResult(_))
    ));
}

#[tokio::test(start_paused = true)]
async fn log_007_no_log_of_the_channel_holds_a_secret_of_a_run() {
    let (log, _guard) = capture_log("debug");
    let mut peer = Peer::admitted().await;
    let _reports = peer
        .link
        .start(given::start_frame(given::RUN))
        .expect("started");
    next(&mut peer).await;
    peer.send(&refresh(6, "codex")).await;
    next(&mut peer).await;
    peer.send(&json!({"type": "state", "run": given::RUN, "state": "running"}))
        .await;
    peer.settle().await;
    let text = log.text();
    assert!(
        text.contains("a frame of the runner"),
        "the frames are logged by type: {text}"
    );
    for secret in [
        given::GIT_TOKEN,
        given::PROMPT,
        "sign-in-secret-bytes",
        "eyJuZXciOjF9",
    ] {
        assert!(!text.contains(secret), "{secret} in the log");
    }
}
