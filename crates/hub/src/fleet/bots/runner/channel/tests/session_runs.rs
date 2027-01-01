use anima_runner_channel::{
    admission::Need,
    message::{FromHub, RefreshOutcome, StopReason},
};
use chrono::TimeDelta;
use serde_json::json;
use uuid::Uuid;

use super::{
    super::{Link, RunReport, StoreFrame, Unavailable},
    given::{self, Peer},
};
use crate::fleet::events::process_log::tests::capture::capture_log;

/// The next frame from the hub that is not a ping.
pub(super) async fn next(peer: &mut Peer) -> Option<FromHub> {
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

pub(super) fn refresh(copy: u64, program: &str) -> serde_json::Value {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    json!({"type": "refresh", "run": given::RUN, "program": program, "copy": copy, "signIn": STANDARD.encode(b"{\"new\":1}")})
}

/// The outcome of the next `refreshAck`.
pub(super) async fn acked(peer: &mut Peer) -> RefreshOutcome {
    let Some(FromHub::RefreshAck(ack)) = next(peer).await else {
        panic!("an answer");
    };
    ack.outcome
}

#[tokio::test(start_paused = true)]
async fn k12_8_2_a_refresh_passes_for_its_program_and_revision_once_in_four_minutes() {
    let mut peer = Peer::admitted().await;
    let mut kept = peer.link.store_frames();
    let _reports = peer
        .link
        .start(given::start_frame(given::RUN))
        .expect("started");
    next(&mut peer).await;
    for wrong in [refresh(6, "codex"), refresh(7, "claude_code")] {
        peer.send(&wrong).await;
        assert_eq!(acked(&mut peer).await, RefreshOutcome::Refused);
    }
    peer.send(&refresh(7, "codex")).await;
    let Some(StoreFrame::Refresh(account, passed)) = kept.recv().await else {
        panic!("a refresh for the store");
    };
    assert_eq!(account, given::account(given::ACCOUNT), "of its start");
    assert_eq!(passed.sign_in.expose(), b"{\"new\":1}");
    peer.send(&refresh(7, "codex")).await;
    assert_eq!(acked(&mut peer).await, RefreshOutcome::Refused, "too soon");
    peer.clock.advance(TimeDelta::minutes(4));
    peer.send(&refresh(7, "codex")).await;
    assert!(kept.recv().await.is_some());
}

#[tokio::test(start_paused = true)]
async fn th218_a_refresh_that_no_task_can_keep_is_refused() {
    let mut peer = Peer::admitted().await;
    let _reports = peer
        .link
        .start(given::start_frame(given::RUN))
        .expect("started");
    next(&mut peer).await;
    peer.send(&refresh(7, "codex")).await;
    assert_eq!(acked(&mut peer).await, RefreshOutcome::Refused);
}

#[tokio::test(start_paused = true)]
async fn th218_a_removal_sends_forget_and_refuses_each_later_refresh_of_its_runs() {
    let mut peer = Peer::admitted().await;
    let mut kept = peer.link.store_frames();
    let _reports = peer
        .link
        .start(given::start_frame(given::RUN))
        .expect("started");
    next(&mut peer).await;
    peer.link.forget_sign_in(given::account(given::ACCOUNT), 7);
    let Some(FromHub::ForgetSignIn(forget)) = next(&mut peer).await else {
        panic!("a forgetSignIn");
    };
    assert_eq!(
        (forget.account.to_string().as_str(), forget.copy),
        (given::ACCOUNT, 7)
    );
    peer.send(&refresh(7, "codex")).await;
    assert_eq!(acked(&mut peer).await, RefreshOutcome::Refused);
    assert!(kept.try_recv().is_err(), "nothing reached the store");
}

#[tokio::test(start_paused = true)]
async fn thr_341_a_removal_of_a_different_account_leaves_the_run_alone() {
    let mut peer = Peer::admitted().await;
    let mut kept = peer.link.store_frames();
    let _reports = peer
        .link
        .start(given::start_frame(given::RUN))
        .expect("started");
    next(&mut peer).await;
    peer.link
        .forget_sign_in(given::account(given::OTHER_ACCOUNT), 9);
    assert!(matches!(
        next(&mut peer).await,
        Some(FromHub::ForgetSignIn(_))
    ));
    peer.send(&refresh(7, "codex")).await;
    assert!(
        matches!(kept.recv().await, Some(StoreFrame::Refresh(..))),
        "both accounts are of one program, and the run keeps its own"
    );
}

#[tokio::test(start_paused = true)]
async fn th218_a_forget_with_no_channel_goes_first_at_the_next_ready() {
    let link = Link::new(Need::PLACEHOLDER);
    link.forget_sign_in(given::account(given::OTHER_ACCOUNT), 3);
    link.forget_sign_in(given::account(given::OTHER_ACCOUNT), 2);
    let mut peer = Peer::admitted_with(link).await;
    peer.send(&given::ready(&[(given::OTHER_RUN, "running")]))
        .await;
    let Some(FromHub::ForgetSignIn(forget)) = next(&mut peer).await else {
        panic!("the forgetSignIn first");
    };
    assert_eq!(
        (forget.account.to_string().as_str(), forget.copy),
        (given::OTHER_ACCOUNT, 3),
        "one frame, with the highest revision"
    );
    assert!(matches!(next(&mut peer).await, Some(FromHub::Stop(_))));
    peer.send(&given::ready(&[])).await;
    peer.link
        .stop(Uuid::nil(), StopReason::Operator)
        .expect("sent");
    assert!(
        matches!(next(&mut peer).await, Some(FromHub::Stop(_))),
        "the forget went once"
    );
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
