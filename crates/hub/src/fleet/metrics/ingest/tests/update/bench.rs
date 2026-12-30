//! The time of an enrolment and of the download of a daemon of 20 MB over loopback HTTP. The
//! release hub gives only a release that the key in the program signed, so this runs in the test
//! build, in release form, with a key of the test:
//! `bun quality/bin/with-postgres.ts cargo test --release -p anima-hub --lib update::bench -- --ignored --nocapture`

use std::{
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::Extension;
use chrono::{DateTime, Utc};
use daemon_core::wire::{DaemonToken, EnrolmentCode};
use reqwest::{Client, Response, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::net::TcpListener;
use updater_signature::PublicKey;

use super::{batch, shelf_of, told, wanted};
use crate::{
    clock::{Clock, FixedClock},
    fleet::{
        events::ClientAddr,
        metrics::ingest::{
            enrolment::make_code,
            routes::daemon_router_holding,
            tests::{database_now, pve},
        },
        rollout::release::Shelf,
    },
};

const PROGRAM_BYTES: usize = 20_000_000;
const WARM_UPS: u8 = 3;
const ENROLMENTS: u8 = 40;
const DOWNLOADS: usize = 20;

/// The daemon routes on loopback, and a client that keeps its connection.
struct Served {
    origin: String,
    client: Client,
}

impl Served {
    async fn start(pool: &PgPool, now: DateTime<Utc>, shelf: (&Path, PublicKey)) -> Self {
        let clock: Arc<dyn Clock> = Arc::new(FixedClock(now));
        let router = daemon_router_holding(pool.clone(), clock, (Shelf::at(shelf.0), shelf.1));
        let app = router.layer(Extension(ClientAddr("100.64.0.7".parse().unwrap())));
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        Self {
            origin,
            client: Client::new(),
        }
    }

    async fn post(&self, path: &str, token: Option<&str>, body: &Value) -> Response {
        let mut request = self
            .client
            .post(format!("{}{path}", self.origin))
            .header("content-type", "application/json")
            .body(body.to_string());
        if let Some(token) = token {
            request = request.bearer_auth(token);
        }
        request.send().await.unwrap()
    }

    /// The token that the hub gave for a new code of pve, and the time of the request.
    async fn enrol(&self, pool: &PgPool, now: DateTime<Utc>, seed: u8) -> (String, Duration) {
        let code = EnrolmentCode::from_random([seed; 16]);
        let body = json!({ "code": code.expose() });
        let mut conn = pool.acquire().await.unwrap();
        make_code(&mut conn, pve(), code, now).await.unwrap();
        drop(conn);
        let started = Instant::now();
        let response = self.post("/daemon/v1/enrol", None, &body).await;
        assert_eq!(response.status(), StatusCode::OK);
        let answer: Value = serde_json::from_slice(&response.bytes().await.unwrap()).unwrap();
        let time = started.elapsed();
        let token = answer["token"].as_str().unwrap().to_owned();
        assert!(DaemonToken::parse(&token).is_some());
        (token, time)
    }

    async fn download(&self, token: &str, program: &[u8]) -> Duration {
        let started = Instant::now();
        let response = self
            .post("/daemon/v1/update/file", Some(token), &wanted())
            .await;
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.bytes().await.unwrap();
        let time = started.elapsed();
        assert!(bytes == program, "the file that came is not the file kept");
        time
    }
}

/// Prints the median for `bench.py`.
fn report(name: &str, mut samples: Vec<Duration>) {
    samples.sort_unstable();
    let median = samples[samples.len() / 2].as_secs_f64() * 1000.0;
    println!("METRIC {name}.p50 {median:.3} ms");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
#[ignore = "a benchmark; run it alone and in release form"]
async fn rol_009_bench_an_enrolment_and_the_download_of_a_daemon(pool: PgPool) {
    let now = database_now(&pool).await;
    let mut program = vec![0; PROGRAM_BYTES];
    getrandom::fill(&mut program).unwrap();
    let (shelf, public) = shelf_of(&program);
    let hub = Served::start(&pool, now, (shelf.path(), public)).await;

    let mut token = String::new();
    let mut enrolments = Vec::new();
    for seed in 1..=WARM_UPS + ENROLMENTS {
        let (given, time) = hub.enrol(&pool, now, seed).await;
        token = given;
        if seed > WARM_UPS {
            enrolments.push(time);
        }
    }

    let pushed = hub.post("/daemon/v1/push", Some(&token), &batch(now)).await;
    assert!(pushed.status().is_success(), "{}", pushed.status());
    told(&pool, "0.3.0").await;
    let mut downloads = Vec::new();
    for round in 0..usize::from(WARM_UPS) + DOWNLOADS {
        let time = hub.download(&token, &program).await;
        if round >= usize::from(WARM_UPS) {
            downloads.push(time);
        }
    }
    report("DaemonDownload", downloads);
    report("DaemonEnrol", enrolments);
}
