//! The frames that the channel hands to the store (K12 Sections 6 and 8.2; TH217, TH218): a kept
//! refresh gives the run its new revision, the read at the end of a run passes once within the
//! four minutes, a `forgetSignIn` of an older revision leaves a run of a newer copy alone, and
//! each `installed` reaches the store for its audit entry.

use anima_runner_channel::message::{FromHub, RefreshOutcome};
use serde_json::json;
use uuid::Uuid;

use super::{
    super::{RunReport, StoreFrame},
    given::{self, Peer},
    session_runs::{acked, next, refresh},
};

/// A `refresh` of [`given::RUN`] read at the end of the run.
fn last(copy: u64) -> serde_json::Value {
    let mut frame = refresh(copy, "codex");
    frame["last"] = json!(true);
    frame
}

/// The queue of the store, and the reports of the run.
type Queues = (
    tokio::sync::mpsc::Receiver<StoreFrame>,
    tokio::sync::mpsc::Receiver<RunReport>,
);

/// A peer with [`given::RUN`] started at revision 7, and its queues.
async fn started() -> (Peer, Queues) {
    let mut peer = Peer::admitted().await;
    let kept = peer.link.store_frames();
    let reports = peer
        .link
        .start(given::start_frame(given::RUN))
        .expect("started");
    next(&mut peer).await;
    (peer, (kept, reports))
}

fn run() -> Uuid {
    given::RUN.parse().expect("a run")
}

#[tokio::test(start_paused = true)]
async fn th218_a_kept_refresh_gives_the_run_its_new_revision() {
    let (mut peer, (mut kept, _reports)) = started().await;
    peer.send(&refresh(7, "codex")).await;
    assert!(matches!(kept.recv().await, Some(StoreFrame::Refresh(..))));
    peer.link
        .refresh_ack(run(), (RefreshOutcome::Kept, Some(8)))
        .expect("answered");
    let Some(FromHub::RefreshAck(ack)) = next(&mut peer).await else {
        panic!("the answer");
    };
    assert_eq!((ack.outcome, ack.copy), (RefreshOutcome::Kept, Some(8)));
    peer.clock.advance(chrono::TimeDelta::minutes(4));
    peer.send(&refresh(7, "codex")).await;
    assert_eq!(
        acked(&mut peer).await,
        RefreshOutcome::Refused,
        "the revision that the run no longer holds"
    );
    peer.clock.advance(chrono::TimeDelta::minutes(4));
    peer.send(&refresh(8, "codex")).await;
    let Some(StoreFrame::Refresh(_, second)) = kept.recv().await else {
        panic!("the second refresh, at the new revision");
    };
    assert_eq!(second.copy, 8);
}

#[tokio::test(start_paused = true)]
async fn th218_the_last_refresh_of_a_run_passes_once_within_four_minutes() {
    let (mut peer, (mut kept, _reports)) = started().await;
    peer.send(&refresh(7, "codex")).await;
    assert!(matches!(kept.recv().await, Some(StoreFrame::Refresh(..))));
    peer.send(&last(7)).await;
    let Some(StoreFrame::Refresh(_, at_end)) = kept.recv().await else {
        panic!("the last refresh is not held to the four minutes");
    };
    assert!(at_end.last);
    peer.send(&last(7)).await;
    assert_eq!(acked(&mut peer).await, RefreshOutcome::Refused, "once");
    peer.clock.advance(chrono::TimeDelta::minutes(5));
    peer.send(&refresh(7, "codex")).await;
    assert_eq!(
        acked(&mut peer).await,
        RefreshOutcome::Refused,
        "nothing after the last"
    );
}

#[tokio::test(start_paused = true)]
async fn th218_a_forget_of_an_older_revision_leaves_a_run_of_a_newer_copy_alone() {
    let (mut peer, (mut kept, _reports)) = started().await;
    peer.link.forget_sign_in(given::account(given::ACCOUNT), 6);
    assert!(matches!(
        next(&mut peer).await,
        Some(FromHub::ForgetSignIn(_))
    ));
    peer.send(&refresh(7, "codex")).await;
    assert!(
        matches!(kept.recv().await, Some(StoreFrame::Refresh(..))),
        "the run of revision 7 still refreshes"
    );
}

#[tokio::test(start_paused = true)]
async fn th217_installed_reaches_the_store_for_its_audit_entry() {
    let (mut peer, (mut kept, _reports)) = started().await;
    let sha256 = "ab".repeat(32);
    peer.send(&json!({
        "type": "installed", "request": Uuid::now_v7(), "program": "codex", "version": "0.71.0",
        "outcome": "installed", "source": "https://vendor.example/install.sh", "sha256": sha256
    }))
    .await;
    let Some(StoreFrame::Installed(installed)) = kept.recv().await else {
        panic!("the install for its audit entry");
    };
    assert_eq!(installed.sha256.as_deref(), Some(sha256.as_str()));
}
