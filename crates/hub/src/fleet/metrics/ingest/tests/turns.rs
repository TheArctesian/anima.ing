//! MET-017, K8 Section 6: a daemon request that gets no turn is `UNAVAILABLE` before it waits
//! for the database.

use std::{sync::Arc, time::Duration};

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use daemon_core::wire::DaemonToken;
use http_body_util::BodyExt as _;
use serde_json::json;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio::{task::JoinHandle, time::Instant};
use tower::ServiceExt as _;

use super::{
    STORED_KEYLESS, database_now, enrolled, enrolled_pve, enrolment::waits_for_locks, pve, renewed,
};
use crate::{
    clock::{Clock, FixedClock},
    fleet::{
        events::{Bus, ClientAddr},
        metrics::ingest::{
            routes::{Deadlines, daemon_router_within},
            turns::{ADDRESS_REQUESTS, DAEMON_REQUESTS, TOOL_CALLS, Turns},
        },
    },
    ids::DeviceId,
};

mod floods;

/// Device `n` of the devices fixture: 1 is pve-01, 2 docker-host.
fn device(n: u8) -> DeviceId {
    format!("0190a000-0000-7000-8002-0000000000{n:02x}")
        .parse()
        .unwrap()
}

fn address(n: u8) -> ClientAddr {
    ClientAddr(format!("100.64.0.{n}").parse().unwrap())
}

fn batch(device: DeviceId, now: DateTime<Utc>) -> String {
    let at = now.duration_trunc(TimeDelta::seconds(10)).unwrap();
    json!({
        "device": device.to_string(),
        "series": [{ "kind": "cpu_percent" }],
        "points": [{ "at": at.format("%Y-%m-%dT%H:%M:%SZ").to_string(), "mean": [5.0] }],
    })
    .to_string()
}

async fn post(
    router: Router,
    (path, from): (&str, ClientAddr),
    bearer: Option<String>,
    body: Body,
) -> (StatusCode, String) {
    let mut request = Request::post(path).header("content-type", "application/json");
    if let Some(bearer) = bearer {
        request = request.header("authorization", format!("Bearer {bearer}"));
    }
    let mut request = request.body(body).unwrap();
    request.extensions_mut().insert(from);
    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

async fn send(
    router: Router,
    from: ClientAddr,
    token: &DaemonToken,
    body: String,
) -> (StatusCode, String) {
    let bearer = Some(token.expose().to_owned());
    post(router, ("/daemon/v1/push", from), bearer, Body::from(body)).await
}

fn spawn_push(
    router: &Router,
    from: ClientAddr,
    token: &DaemonToken,
    body: String,
) -> JoinHandle<(StatusCode, String)> {
    let (router, token) = (router.clone(), DaemonToken::parse(token.expose()).unwrap());
    tokio::spawn(async move { send(router, from, &token, body).await })
}

/// Far past every bound these tests check, so an answer within [`at_once`] waited for nothing.
const PATIENT: Deadlines = Deadlines {
    answer: Duration::from_mins(1),
    body: Duration::from_secs(30),
    request: Duration::from_secs(30),
};

const SHORT: Duration = Duration::from_millis(200);

fn router_within(pool: &PgPool, now: DateTime<Utc>, deadlines: Deadlines) -> Router {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(now));
    daemon_router_within(pool.clone(), Bus::new(1024), clock, deadlines)
}

fn router(pool: &PgPool, now: DateTime<Utc>) -> Router {
    router_within(pool, now, PATIENT)
}

async fn hold_row(
    pool: &PgPool,
    sql: &str,
    id: DeviceId,
) -> sqlx::Transaction<'static, sqlx::Postgres> {
    let mut holder = pool.begin().await.unwrap();
    sqlx::query(sql)
        .bind(id)
        .execute(&mut *holder)
        .await
        .unwrap();
    holder
}

/// A pool as the hub's for the routes; the test's own pool holds the rows and watches the locks.
async fn hub_pool(pool: &PgPool) -> PgPool {
    PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(1))
        .connect_with((*pool.connect_options()).clone())
        .await
        .unwrap()
}

const DAEMON_ROW: &str = "SELECT 1 FROM metrics.daemons WHERE device_id = $1 FOR UPDATE";

/// The renewed token's first uses wait to promote it, before their device is known.
async fn renewed_pve(pool: &PgPool, now: DateTime<Utc>) -> DaemonToken {
    let current = enrolled_pve(pool, now, 1).await;
    let next = DaemonToken::from_random([9; 32]);
    let presented = DaemonToken::parse(next.expose()).unwrap();
    renewed(pool, (&current, next), now).await.unwrap();
    presented
}

fn unavailable() -> (StatusCode, String) {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        r#"{"error":"UNAVAILABLE"}"#.to_owned(),
    )
}

async fn within(
    limit: Duration,
    answer: impl Future<Output = (StatusCode, String)>,
) -> (StatusCode, String) {
    tokio::time::timeout(limit, answer)
        .await
        .expect("answered in time")
}

async fn at_once(answer: impl Future<Output = (StatusCode, String)>) -> (StatusCode, String) {
    within(Duration::from_secs(5), answer).await
}

#[test]
fn met_017_a_device_has_one_turn_and_an_address_two_until_they_end() {
    let turns = Turns::new(DAEMON_REQUESTS, PATIENT.request);
    let first = turns.device(pve()).expect("a free turn");
    assert!(turns.device(pve()).is_none(), "taken by the first push");
    assert!(
        turns.device(device(2)).is_some(),
        "another device is not held up"
    );
    drop(first);
    assert!(
        turns.device(pve()).is_some(),
        "free again once the first ended"
    );

    let one = address(7).0;
    let held: Vec<_> = (0..ADDRESS_REQUESTS)
        .map(|_| turns.address(one).unwrap())
        .collect();
    assert!(turns.address(one).is_none());
    assert!(turns.address(address(8).0).is_some());
    drop(held);
    assert!(turns.address(one).is_some());
}

#[tokio::test(start_paused = true)]
async fn met_017_a_request_waits_in_order_for_a_turn_up_to_its_deadline() {
    let wait = Deadlines::HUB.request;
    let turns = Turns::new(DAEMON_REQUESTS, wait);
    let mut held = Vec::new();
    for _ in 0..DAEMON_REQUESTS {
        held.push(turns.request().await.unwrap());
    }
    let started = Instant::now();
    assert!(turns.request().await.is_none());
    assert_eq!(started.elapsed(), wait);

    let waiting = tokio::spawn({
        let turns = turns.clone();
        async move { turns.request().await.is_some() }
    });
    tokio::time::sleep(wait / 2).await;
    held.pop();
    assert!(
        waiting.await.unwrap(),
        "the turn that ended went to the waiting request"
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn met_017_a_second_push_of_a_device_is_unavailable_at_once_and_others_are_not_held_up(
    pool: PgPool,
) {
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 1).await;
    let neighbour = enrolled(&pool, device(2), now, 2).await;
    let router = router(&hub_pool(&pool).await, now);
    let device_row = "SELECT 1 FROM devices.devices WHERE id = $1 FOR UPDATE";
    let holder = hold_row(&pool, device_row, pve()).await;
    let first = spawn_push(&router, address(7), &token, batch(pve(), now));
    assert!(
        waits_for_locks(&pool, &first, 1).await,
        "the first push waits for pve-01's row"
    );

    let second = send(router.clone(), address(7), &token, batch(pve(), now));
    assert_eq!(at_once(second).await, unavailable());
    let other = send(
        router.clone(),
        address(8),
        &neighbour,
        batch(device(2), now),
    );
    assert_eq!(at_once(other).await.0, STORED_KEYLESS);

    holder.rollback().await.unwrap();
    assert_eq!(first.await.unwrap().0, STORED_KEYLESS);
    let next = send(router.clone(), address(7), &token, batch(pve(), now));
    assert_eq!(next.await.0, STORED_KEYLESS, "the turn ended with the push");
}

/// Ten pushes wait to promote a renewed token while the daemon row is held; only
/// `DAEMON_REQUESTS` take a connection, the rest wait for a turn without one.
#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn met_017_daemon_requests_never_hold_more_than_their_share_of_the_pool(pool: PgPool) {
    let now = database_now(&pool).await;
    let presented = renewed_pve(&pool, now).await;
    let small = hub_pool(&pool).await;
    let deadlines = Deadlines {
        request: SHORT,
        ..PATIENT
    };
    let router = router_within(&small, now, deadlines);
    let holder = hold_row(&pool, DAEMON_ROW, pve()).await;

    let pushes: Vec<_> = (0..10)
        .map(|n| spawn_push(&router, address(10 + n), &presented, batch(pve(), now)))
        .collect();
    tokio::time::sleep(SHORT / 2).await;
    assert!(
        small.acquire().await.is_ok(),
        "the daemons took the whole pool"
    );
    let answered = tokio::time::timeout(Duration::from_secs(10), async {
        while pushes.iter().filter(|push| push.is_finished()).count() < 10 - DAEMON_REQUESTS {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await;
    assert!(
        answered.is_ok(),
        "more than {DAEMON_REQUESTS} pushes waited for the row"
    );
    assert!(
        small.acquire().await.is_ok(),
        "the daemons took the whole pool"
    );

    holder.rollback().await.unwrap();
    let mut answers = Vec::new();
    for push in pushes {
        answers.push(push.await.unwrap());
    }
    let refused = answers.iter().filter(|answer| **answer == unavailable());
    assert!(refused.count() >= 10 - DAEMON_REQUESTS, "{answers:?}");
    let stored = answers
        .iter()
        .filter(|(status, _)| *status == STORED_KEYLESS);
    assert!(stored.count() >= 1, "{answers:?}");
}

/// K10 Section 6.5 E: a device has 8 calls of a tool in progress, and the calls of all devices leave
/// the turns that the pushes and the claims need.
#[tokio::test(start_paused = true)]
async fn k10_6_5_e_the_calls_of_the_tools_take_no_turn_of_a_push() {
    let turns = Turns::new(DAEMON_REQUESTS, Duration::from_secs(2));
    let mut held: Vec<_> = (0..TOOL_CALLS)
        .map(|_| turns.tool_call(device(1)).expect("a call"))
        .collect();
    assert_eq!(held.len(), 8);
    assert!(turns.tool_call(device(1)).is_none(), "the ninth");
    assert!(turns.tool_call(device(2)).is_some(), "another device");
    held.pop();
    assert!(turns.tool_call(device(1)).is_some(), "one ended");

    let calls = [turns.tool_request().await, turns.tool_request().await];
    assert!(calls.iter().all(Option::is_some));
    assert!(turns.tool_request().await.is_none(), "a third call");
    let pushes = [turns.request().await, turns.request().await];
    assert!(pushes.iter().all(Option::is_some), "two pushes");
}
