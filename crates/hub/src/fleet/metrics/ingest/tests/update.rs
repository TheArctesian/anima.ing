//! The update member of a batch and the update routes (K8 Sections 8.1 and 8.3; ROL-009,
//! ROL-023): a batch keeps what the daemon says of its update, and a release goes only to a
//! device to which the hub tells its version.

use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use daemon_core::wire::DaemonToken;
use http_body_util::BodyExt as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt as _;

use super::{database_now, enrolled_pve, push, pve};
use crate::{
    clock::{Clock, FixedClock},
    fleet::{
        events::ClientAddr, metrics::ingest::routes::daemon_router_holding, rollout::release::Shelf,
    },
};

/// A batch at `now` with an update member; its point is on the 10-second step of a batch (K8).
fn batch(now: DateTime<Utc>) -> Value {
    let at = now.duration_trunc(TimeDelta::seconds(10)).unwrap();
    json!({
        "device": pve().to_string(),
        "series": [{ "kind": "cpu_percent" }],
        "points": [{ "at": at.format("%Y-%m-%dT%H:%M:%SZ").to_string(), "mean": [5.0] }],
        "update": {
            "target": "linux-x86_64",
            "switch": "on",
            "previous": "0.2.3",
            "busy": false,
            "last": { "version": "0.3.0", "result": "rolled_back", "cause": "no_check", "tries": 1 }
        },
    })
}

/// The status and the refusal code of `POST path` for 0.3.0 of linux-x86_64, with an empty shelf.
async fn asked(
    pool: &PgPool,
    now: DateTime<Utc>,
    token: &DaemonToken,
    path: &str,
) -> (StatusCode, Value) {
    let shelf_root = tempfile::tempdir().unwrap();
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(now));
    let router = daemon_router_holding(pool.clone(), clock, Shelf::at(shelf_root.path()));
    let body = json!({ "version": "0.3.0", "target": "linux-x86_64" }).to_string();
    let mut request = Request::post(path)
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", token.expose()))
        .body(Body::from(body))
        .unwrap();
    let client = ClientAddr("100.64.0.7".parse().unwrap());
    request.extensions_mut().insert(client);
    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn told(pool: &PgPool, version: &str) {
    sqlx::query("UPDATE rollout.machines SET told = $2 WHERE device_id = $1")
        .bind(pve())
        .bind(version)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_023_a_batch_keeps_what_the_daemon_says_of_its_update(pool: PgPool) {
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 41).await;
    assert!(push(&pool, now, &token, &batch(now)).await.is_success());

    let kept: (Option<String>, Option<bool>, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT target, switch_on, previous, last_result FROM rollout.machines WHERE device_id = $1",
    )
    .bind(pve())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        kept,
        (
            Some("linux-x86_64".to_owned()),
            Some(true),
            Some("0.2.3".to_owned()),
            Some("rolled_back".to_owned()),
        )
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_009_r_908_a_device_with_no_batch_gets_no_release(pool: PgPool) {
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 42).await;
    for path in ["/daemon/v1/update/record", "/daemon/v1/update/file"] {
        let (status, body) = asked(&pool, now, &token, path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(body["error"], "NO_RELEASE", "{path}");
    }
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_009_a_told_version_that_the_hub_does_not_keep_is_no_release(pool: PgPool) {
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 43).await;
    assert!(push(&pool, now, &token, &batch(now)).await.is_success());
    told(&pool, "0.3.0").await;
    let (status, body) = asked(&pool, now, &token, "/daemon/v1/update/record").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "NO_RELEASE");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_009_a_request_with_no_token_is_refused(pool: PgPool) {
    let now = database_now(&pool).await;
    let stranger = DaemonToken::from_random([44; 32]);
    let (status, _) = asked(&pool, now, &stranger, "/daemon/v1/update/record").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// The status of the update check of pve, and how many it has (R-908 item 1).
async fn update_check(pool: &PgPool) -> (i64, Option<String>) {
    sqlx::query_as(
        "SELECT count(*), max(status) FROM checks.checks WHERE device_id = $1 AND type = 'update'",
    )
    .bind(pve())
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn r_908_a_rollback_of_the_daemon_puts_its_update_check_down(pool: PgPool) {
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 45).await;
    assert!(push(&pool, now, &token, &batch(now)).await.is_success());
    assert_eq!(update_check(&pool).await, (1, Some("down".to_owned())));

    let later = now + TimeDelta::seconds(30);
    assert!(push(&pool, later, &token, &batch(later)).await.is_success());
    assert_eq!(
        update_check(&pool).await.0,
        1,
        "one update check for each device"
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn r_908_a_daemon_that_no_longer_updates_itself_loses_its_update_check(pool: PgPool) {
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 46).await;
    assert!(push(&pool, now, &token, &batch(now)).await.is_success());
    let later = now + TimeDelta::seconds(30);
    let mut legacy = batch(later);
    legacy.as_object_mut().unwrap().remove("update");
    assert!(push(&pool, later, &token, &legacy).await.is_success());
    assert_eq!(update_check(&pool).await, (0, None));
}
