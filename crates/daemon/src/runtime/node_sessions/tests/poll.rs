//! The long request for reads, driven by a fake hub and by a clock that the test holds.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use chrono::Utc;
use daemon_core::wire::DaemonToken;
use serde_json::{Value, json};
use uuid::Uuid;

use super::super::poll::{IDLE, Polled, REFUSED, RETRY, Reader, hold, wait_after};
use super::{CLAUDE_ID, MARKER, user};
use crate::config::{home::Home, origin::Origin, private_file};
use crate::hub::{HubClient, TIMEOUT};
use crate::runtime::HubTarget;
use crate::token_store::{Credential, TokenStore};

#[tokio::test]
async fn k8_13_2_the_long_request_asks_again_at_once_and_waits_5_seconds_after_a_failure() {
    let script = Arc::new(Mutex::new(VecDeque::from([
        Polled::Failed,
        Polled::Failed,
        Polled::Answered,
        Polled::Empty,
        Polled::Idle,
        Polled::Refused,
        Polled::Empty,
    ])));
    let slept = Arc::new(Mutex::new(Vec::new()));
    let rounds = Arc::clone(&script);
    let clock = Arc::clone(&slept);
    hold(
        move || {
            let next = rounds.lock().unwrap().pop_front();
            async move { next }
        },
        move |wait| {
            clock.lock().unwrap().push(wait);
            async {}
        },
    )
    .await;
    assert_eq!(*slept.lock().unwrap(), [RETRY, RETRY, IDLE, REFUSED]);
    assert_eq!(RETRY, Duration::from_secs(5));
    assert_eq!(wait_after(Polled::Answered), None);
}

/// A hub that gives one batch of reads, then none, and keeps each answer it gets.
#[derive(Clone)]
struct FakeHub {
    reads: Arc<Mutex<VecDeque<Value>>>,
    polls: Arc<Mutex<usize>>,
    answers: Arc<Mutex<Vec<Value>>>,
}

async fn give_reads(State(hub): State<FakeHub>) -> (StatusCode, Json<Value>) {
    *hub.polls.lock().unwrap() += 1;
    match hub.reads.lock().unwrap().pop_front() {
        Some(reads) => (StatusCode::OK, Json(reads)),
        None => (StatusCode::NO_CONTENT, Json(Value::Null)),
    }
}

async fn take_answer(State(hub): State<FakeHub>, Json(body): Json<Value>) -> StatusCode {
    hub.answers.lock().unwrap().push(body);
    StatusCode::NO_CONTENT
}

async fn reader(user: &Path, home: &Path, reads: Vec<Value>) -> (Reader, FakeHub) {
    let hub = FakeHub {
        reads: Arc::new(Mutex::new(reads.into())),
        polls: Arc::new(Mutex::new(0)),
        answers: Arc::new(Mutex::new(Vec::new())),
    };
    let app = Router::new()
        .route("/daemon/v1/sessions/reads", post(give_reads))
        .route("/daemon/v1/sessions/content", post(take_answer))
        .with_state(hub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url: reqwest::Url = format!("http://{}/", listener.local_addr().unwrap())
        .parse()
        .unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await });
    let home = Home::at(home.join("daemon"));
    // The macOS Keychain store names the folder of the daemon, so the folder must exist first.
    home.ensure().unwrap();
    let origin = Origin::parse("https://example.invalid").unwrap();
    let device = Uuid::now_v7();
    let tokens = TokenStore::open(&home);
    tokens
        .save_new(
            &Credential {
                token: DaemonToken::from_random([7; 32]),
                expires_at: Utc::now() + chrono::TimeDelta::hours(1),
                hub: origin.clone(),
            },
            device,
        )
        .unwrap();
    let target = HubTarget {
        hub: Arc::new(HubClient::new(url.clone(), TIMEOUT).unwrap()),
        device,
        origin,
        tokens,
    };
    let reader = Reader {
        home,
        user: user.to_path_buf(),
        target,
        hub: HubClient::new(url, TIMEOUT).unwrap(),
    };
    (reader, hub)
}

/// Turns on the switch of OD-THR19 at the daemon's home.
fn share_content(reader: &Reader) {
    private_file::write(
        reader.home.dir(),
        "thread-sync.json",
        br#"{"shareTranscripts":true}"#,
    )
    .unwrap();
}

#[tokio::test]
async fn thr_288_od_thr19_reads_are_answered_only_while_the_switch_lets_content_leave() {
    let user = user(3);
    let home = tempfile::tempdir().unwrap();
    let asked = || {
        json!({ "reads": [
            { "read": Uuid::now_v7(), "program": "claude_code", "id": CLAUDE_ID },
            { "read": Uuid::now_v7(), "program": "codex", "id": "019a0000-unknown" },
        ]})
    };
    let (reader, hub) = reader(user.path(), home.path(), vec![asked(), asked()]).await;
    // R-769: the switch of OD-THR19 is off by default. The daemon still holds the
    // request, so the hub does not count the node as down, and refuses each read with a state.
    assert_eq!(reader.round().await, Polled::Answered);
    assert_eq!(*hub.polls.lock().unwrap(), 1);
    let refused = hub.answers.lock().unwrap().drain(..).collect::<Vec<_>>();
    assert_eq!(refused.len(), 2);
    for answer in &refused {
        assert_eq!(answer["state"], "not_shared", "{answer}");
        assert_eq!(answer["entries"], json!([]));
        assert_eq!(answer["more"], false);
        assert!(!answer.to_string().contains(MARKER));
    }

    share_content(&reader);
    assert_eq!(reader.round().await, Polled::Answered);
    assert_eq!(reader.round().await, Polled::Empty);
    let answers = hub.answers.lock().unwrap().clone();
    assert_eq!(answers.len(), 2);
    assert_eq!(answers[0]["state"], "read");
    assert_eq!(answers[0]["device"], json!(reader.target.device));
    assert!(answers[0].to_string().contains(MARKER));
    assert_eq!(answers[1]["state"], "gone");
    assert_eq!(answers[1]["entries"], json!([]));
}

#[tokio::test]
async fn th202_a_daemon_with_no_token_for_its_hub_asks_for_no_reads() {
    let user = user(1);
    let home = tempfile::tempdir().unwrap();
    let (mut reader, hub) = reader(user.path(), home.path(), Vec::new()).await;
    // The stored token is for a different hub, so no token can be used.
    reader.target.origin = Origin::parse("https://other.invalid").unwrap();
    assert_eq!(reader.round().await, Polled::Idle);
    assert_eq!(*hub.polls.lock().unwrap(), 0);
}

#[tokio::test]
async fn k8_13_2_a_hub_that_cannot_be_reached_is_a_failure_and_a_refused_token_waits() {
    let user = user(1);
    let home = tempfile::tempdir().unwrap();
    let (mut reader, _) = reader(user.path(), home.path(), Vec::new()).await;
    share_content(&reader);
    reader.hub = HubClient::new("http://127.0.0.1:9/".parse().unwrap(), TIMEOUT).unwrap();
    assert_eq!(reader.round().await, Polled::Failed);
    let app = Router::new().route(
        "/daemon/v1/sessions/reads",
        post(|| async {
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error":"TOKEN_REFUSED"})),
            )
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    reader.hub = HubClient::new(url.parse().unwrap(), TIMEOUT).unwrap();
    assert_eq!(reader.round().await, Polled::Refused);
}
