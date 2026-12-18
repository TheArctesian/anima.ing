//! A hub that answers `UNAVAILABLE` on the update routes is busy, and the try did not fail (ROL-032;
//! U11 review of the hub, F1). The fake hub serves the two update routes of K8 Section 8.3 over
//! HTTP on the loopback; the instructions come at times that the test gives.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Router, routing::post};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use daemon_core::wire::{DaemonToken, UpdateInstruction};
use serde_json::json;

use super::{Bench, TIME, program, record, version};
use crate::hub::{HubClient, TIMEOUT};
use crate::update::fetch::{BUSY_LIMIT, Updates};
use crate::update::report::REFUSED_FILE;
use crate::update::unit::REQUEST_FILE;
use crate::update::verify::ReleaseKeys;

const NOW: i64 = 1_800_000_000;

/// What the file route answers: `UNAVAILABLE` for the first `busy` requests, then the file, or
/// `NO_RELEASE` for each request.
#[derive(Clone)]
struct FakeHub {
    record: Arc<serde_json::Value>,
    file: Arc<Vec<u8>>,
    busy: usize,
    no_release: bool,
    files: Arc<AtomicUsize>,
}

fn refusal(status: StatusCode, code: &str) -> Response {
    (status, axum::Json(json!({ "error": code }))).into_response()
}

impl FakeHub {
    fn new(bench: &Bench, busy: usize) -> Self {
        let bytes = program("good", "0.3.0");
        let (signed, signature) =
            release_record::sign(&record("0.3.0", &bytes), &bench.key, TIME).unwrap();
        Self {
            record: Arc::new(json!({ "record": STANDARD.encode(signed), "signature": signature })),
            file: Arc::new(bytes),
            busy,
            no_release: false,
            files: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn file_answer(&self) -> Response {
        let seen = self.files.fetch_add(1, Ordering::SeqCst);
        if self.no_release {
            refusal(StatusCode::NOT_FOUND, "NO_RELEASE")
        } else if seen < self.busy {
            refusal(StatusCode::SERVICE_UNAVAILABLE, "UNAVAILABLE")
        } else {
            (
                [("content-type", "application/octet-stream")],
                self.file.as_ref().clone(),
            )
                .into_response()
        }
    }

    async fn serve(self) -> Arc<HubClient> {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let record = self.record.clone();
        let router = Router::new()
            .route(
                "/daemon/v1/update/record",
                post(move || async move { axum::Json(record.as_ref().clone()) }),
            )
            .route(
                "/daemon/v1/update/file",
                post(move || async move { self.file_answer() }),
            );
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        Arc::new(HubClient::new(url.parse().unwrap(), TIMEOUT).unwrap())
    }
}

/// The daemon of the bench at 0.2.0, which trusts the key of the bench.
fn updates(bench: &Bench) -> Updates {
    let root = bench.layout.programs.parent().unwrap();
    let keys = ReleaseKeys::new(vec![bench.key.public_key()]);
    Updates::below(root, version("0.2.0"), keys)
}

fn told() -> UpdateInstruction {
    UpdateInstruction {
        version: "0.3.0".to_owned(),
        again: false,
    }
}

/// One instruction at `now`, and the end of the fetch that it starts.
async fn instruct(updates: &mut Updates, hub: &Arc<HubClient>, now: i64) {
    let token = DaemonToken::from_random([7; 32]);
    updates.follow_at(&told(), (hub.clone(), token), now);
    updates.fetched().await;
}

#[tokio::test]
async fn rol_032_a_busy_hub_costs_no_try_and_the_file_comes_at_a_later_instruction() {
    let bench = Bench::new("0.2.0");
    let fake = FakeHub::new(&bench, 2);
    let files = fake.files.clone();
    let hub = fake.serve().await;
    let mut updates = updates(&bench);
    let mut asked_at = Vec::new();
    for now in NOW..NOW + 60 {
        let before = files.load(Ordering::SeqCst);
        instruct(&mut updates, &hub, now).await;
        if files.load(Ordering::SeqCst) > before {
            asked_at.push(now - NOW);
        }
        assert!(
            !bench.layout.inbox.join(REFUSED_FILE).exists(),
            "a busy hub is not a refused try"
        );
        if bench.layout.inbox.join(REQUEST_FILE).exists() {
            break;
        }
    }
    assert!(
        bench.layout.inbox.join(REQUEST_FILE).exists(),
        "the request is written"
    );
    assert_eq!(
        asked_at.len(),
        3,
        "two busy answers, then the file: {asked_at:?}"
    );
    let gaps = [asked_at[1] - asked_at[0], asked_at[2] - asked_at[1]];
    assert!(
        gaps[0] >= 2 && gaps[1] >= 4,
        "the waits of K8 Section 7 grow: {asked_at:?}"
    );
}

#[tokio::test]
async fn rol_032_a_hub_that_stays_busy_ends_the_fetch_as_fetch_failed() {
    let bench = Bench::new("0.2.0");
    let hub = FakeHub::new(&bench, usize::MAX).serve().await;
    let mut updates = updates(&bench);
    let refused = bench.layout.inbox.join(REFUSED_FILE);
    let mut now = NOW;
    while !refused.exists() && now < NOW + 2 * BUSY_LIMIT {
        instruct(&mut updates, &hub, now).await;
        now += 10;
    }
    let outcome: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&refused).unwrap()).unwrap();
    assert_eq!(
        (outcome["result"].as_str(), outcome["cause"].as_str()),
        (Some("refused"), Some("fetch_failed"))
    );
    let waited = now - NOW;
    assert!(
        (BUSY_LIMIT..BUSY_LIMIT + 120).contains(&waited),
        "the limit of the wait: {waited} s"
    );
    assert!(!bench.layout.inbox.join(REQUEST_FILE).exists());
}

#[tokio::test]
async fn k8_8_3_no_release_drops_the_instruction_with_no_refusal_and_no_wait() {
    let bench = Bench::new("0.2.0");
    let fake = FakeHub {
        no_release: true,
        ..FakeHub::new(&bench, 0)
    };
    let files = fake.files.clone();
    let hub = fake.serve().await;
    let mut updates = updates(&bench);
    instruct(&mut updates, &hub, NOW).await;
    assert_eq!(
        files.load(Ordering::SeqCst),
        1,
        "one request: no tries after a 404"
    );
    assert!(!bench.layout.inbox.join(REFUSED_FILE).exists());
    assert!(!bench.layout.inbox.join(REQUEST_FILE).exists());
}
