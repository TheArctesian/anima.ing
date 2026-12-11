//! `POST /daemon/v1/screen-sharing/vnc` and the `screenSharing` member of a push (K8 Section 11;
//! LVS-005, LVS-006, LOG-007).

use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use daemon_core::device_key::HEADER;
use http_body_util::BodyExt as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt as _;
use uuid::Uuid;

use crate::{
    clock::{Clock, FixedClock},
    fleet::{
        credentials::{self, PasswordKind},
        events::{Bus, ClientAddr},
        metrics::ingest::{
            routes::{Deadlines, daemon_router_within},
            tests::{Keyed, database_now, keyed, pve},
        },
    },
    ids::DeviceId,
};

const ROUTE: &str = "/daemon/v1/screen-sharing/vnc";
const PASSWORD: &str = "k7Qz2pXw";
const OFFICE_MAC: &str = "0190a000-0000-7000-8002-00000000000a";

async fn post(
    pool: &PgPool,
    now: DateTime<Utc>,
    (path, daemon): (&str, Option<&Keyed>),
    body: String,
) -> (StatusCode, String) {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(now));
    let router = daemon_router_within(pool.clone(), Bus::new(16), clock, Deadlines::HUB);
    let mut request = Request::post(path).header("content-type", "application/json");
    if let Some(daemon) = daemon {
        request = request
            .header("authorization", format!("Bearer {}", daemon.token.expose()))
            .header(HEADER, daemon.header(path, body.as_bytes(), now));
    }
    let mut request = request.body(Body::from(body)).unwrap();
    request
        .extensions_mut()
        .insert(ClientAddr("100.64.0.7".parse().unwrap()));
    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn report(
    device: DeviceId,
    request: Option<Uuid>,
    outcome: &str,
    password: Option<&str>,
) -> String {
    let mut body = json!({ "device": device.to_string(), "request": request, "outcome": outcome });
    if let Some(password) = password {
        body["password"] = json!(password);
    }
    body.to_string()
}

async fn ask(pool: &PgPool, now: DateTime<Utc>) -> Uuid {
    let request = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO devices.screen_sharing_setups (device_id, request_id, state, requested_at) \
         VALUES ($1, $2, 'pending', $3)",
    )
    .bind(pve())
    .bind(request)
    .bind(now)
    .execute(pool)
    .await
    .unwrap();
    request
}

async fn setup(pool: &PgPool) -> Option<(String, Option<String>)> {
    sqlx::query_as("SELECT state, message FROM devices.screen_sharing_setups WHERE device_id = $1")
        .bind(pve())
        .fetch_optional(pool)
        .await
        .unwrap()
}

async fn stored_vnc(pool: &PgPool) -> Option<(String, String)> {
    let secret = credentials::load_password(
        pool,
        &credentials::test_vault(),
        (pve(), "pve-01.home.lan"),
        PasswordKind::Vnc,
    )
    .await
    .unwrap()?;
    let by: String = sqlx::query_scalar(
        "SELECT entered_by FROM credentials.secrets WHERE device_id = $1 AND kind = 'vnc_password'",
    )
    .bind(pve())
    .fetch_one(pool)
    .await
    .unwrap();
    Some((String::from_utf8(secret.expose().to_vec()).unwrap(), by))
}

async fn trail_text(pool: &PgPool) -> (i64, String) {
    let audits: Vec<Value> = sqlx::query_scalar("SELECT to_jsonb(a) FROM events.audit_log a")
        .fetch_all(pool)
        .await
        .unwrap();
    let events: Vec<Value> = sqlx::query_scalar("SELECT to_jsonb(e) FROM events.event_log e")
        .fetch_all(pool)
        .await
        .unwrap();
    let count = i64::try_from(audits.len()).unwrap();
    (count, format!("{audits:?}{events:?}"))
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn lvs_005_the_checks_run_in_the_order_of_k8_section_11(pool: PgPool) {
    let now = database_now(&pool).await;
    let daemon = keyed(&pool, pve(), now, 21).await;
    let request = ask(&pool, now).await;
    let good = report(pve(), Some(request), "set", Some(PASSWORD));
    let cases = [
        (None, good.clone(), StatusCode::UNAUTHORIZED),
        (
            Some(&daemon),
            "x".repeat(5 * 1024),
            StatusCode::PAYLOAD_TOO_LARGE,
        ),
        (
            Some(&daemon),
            "{ not json".to_owned(),
            StatusCode::BAD_REQUEST,
        ),
        (
            Some(&daemon),
            report(pve(), Some(request), "set", Some("nine-char")),
            StatusCode::BAD_REQUEST,
        ),
        (
            Some(&daemon),
            report(pve(), Some(request), "failed", Some(PASSWORD)),
            StatusCode::BAD_REQUEST,
        ),
        (
            Some(&daemon),
            report(
                OFFICE_MAC.parse().unwrap(),
                Some(request),
                "set",
                Some(PASSWORD),
            ),
            StatusCode::FORBIDDEN,
        ),
        (
            Some(&daemon),
            report(pve(), Some(Uuid::new_v4()), "set", Some(PASSWORD)),
            StatusCode::CONFLICT,
        ),
    ];
    for (bearer, body, expected) in cases {
        let (status, _) = post(&pool, now, (ROUTE, bearer), body).await;
        assert_eq!(status, expected);
    }
    assert_eq!(setup(&pool).await.unwrap().0, "pending");
    assert_eq!(stored_vnc(&pool).await, None);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn lvs_005_a_set_report_stores_the_password_as_the_daemons_and_audits_it_once(pool: PgPool) {
    let now = database_now(&pool).await;
    let daemon = keyed(&pool, pve(), now, 22).await;
    let request = ask(&pool, now).await;
    let body = report(pve(), Some(request), "set", Some(PASSWORD));
    let (audits_before, _) = trail_text(&pool).await;
    let (status, _) = post(&pool, now, (ROUTE, Some(&daemon)), body.clone()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        stored_vnc(&pool).await,
        Some((PASSWORD.to_owned(), "daemon".to_owned()))
    );
    assert_eq!(setup(&pool).await.unwrap().0, "set");
    let (audits, text) = trail_text(&pool).await;
    assert_eq!(audits - audits_before, 1);
    assert!(!text.contains(PASSWORD), "LOG-007");
    // The request is finished: the same report again is stale.
    let (status, _) = post(&pool, now, (ROUTE, Some(&daemon)), body).await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn lvs_002_no_server_finishes_the_request_with_its_message_and_no_password(pool: PgPool) {
    let now = database_now(&pool).await;
    let daemon = keyed(&pool, pve(), now, 23).await;
    let request = ask(&pool, now).await;
    let body = report(pve(), Some(request), "no_server", None);
    let (status, _) = post(&pool, now, (ROUTE, Some(&daemon)), body).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (state, message) = setup(&pool).await.unwrap();
    assert_eq!(state, "no_server");
    assert!(message.unwrap().contains("krfb"));
    assert_eq!(stored_vnc(&pool).await, None);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn lvs_006_a_report_with_no_request_repairs_the_password(pool: PgPool) {
    let now = database_now(&pool).await;
    let daemon = keyed(&pool, pve(), now, 24).await;
    let (status, _) = post(
        &pool,
        now,
        (ROUTE, Some(&daemon)),
        report(pve(), None, "failed", None),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = post(
        &pool,
        now,
        (ROUTE, Some(&daemon)),
        report(pve(), None, "set", Some(PASSWORD)),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        stored_vnc(&pool).await,
        Some((PASSWORD.to_owned(), "daemon".to_owned()))
    );
    assert_eq!(setup(&pool).await, None);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn lvs_005_a_push_carries_the_open_request_and_only_while_it_is_open(pool: PgPool) {
    let now = database_now(&pool).await;
    let daemon = keyed(&pool, pve(), now, 25).await;
    let at = now.duration_trunc(TimeDelta::seconds(10)).unwrap();
    let batch = |at: DateTime<Utc>| {
        json!({
            "device": pve().to_string(),
            "series": [{ "kind": "cpu_percent" }],
            "points": [{ "at": at.format("%Y-%m-%dT%H:%M:%SZ").to_string(), "mean": [5.0] }],
        })
        .to_string()
    };
    let push = "/daemon/v1/push";
    let (status, _) = post(&pool, now, (push, Some(&daemon)), batch(at)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let request = ask(&pool, now).await;
    let later = at + TimeDelta::seconds(10);
    let (status, body) = post(&pool, now, (push, Some(&daemon)), batch(later)).await;
    assert_eq!(status, StatusCode::OK);
    let answer: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        answer["screenSharing"],
        json!({ "setUp": request.to_string() })
    );
    let done = report(pve(), Some(request), "set", Some(PASSWORD));
    assert_eq!(
        post(&pool, now, (ROUTE, Some(&daemon)), done).await.0,
        StatusCode::NO_CONTENT
    );
    let last = later + TimeDelta::seconds(10);
    let (status, _) = post(&pool, now, (push, Some(&daemon)), batch(last)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}
