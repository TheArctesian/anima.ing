use std::time::Duration;

use axum::{Extension, http::StatusCode};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{managed_polls::poll, *};
use crate::fleet::agent_threads::Arrivals;

const PATH: &str = "/daemon/v1/threads/entries";
/// Far longer than the test: only a wake-up ends such a wait.
const NEXT_READ: Duration = Duration::from_secs(3600);

fn upload(now: DateTime<Utc>, sequence: i64) -> Value {
    json!({
        "device": pve(),
        "summary": {
            "runnerId": Uuid::from_u128(9), "program": "codex", "state": "working", "title": "A thread",
            "startedAt": now, "activityAt": now, "revision": sequence,
        },
        "entries": [{ "sequence": sequence, "content": { "change": "prompt", "text": "a step" } }],
    })
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn thr_023_a_stored_upload_wakes_the_followers_of_its_thread_and_a_refused_one_does_not(
    pool: PgPool,
) {
    let now = database_now(&pool).await;
    let token = keyed(&pool, pve(), now, 39).await;
    let arrivals = Arrivals::default();
    let router = daemon_router_within(
        pool,
        Bus::new(16),
        Arc::new(FixedClock(now)),
        Deadlines::HUB,
    )
    .layer(Extension(arrivals.clone()));
    let (status, receipt) = poll(&router, PATH, (&token, now), &upload(now, 1)).await;
    assert_eq!(status, StatusCode::OK, "{receipt}");
    let mut follower = arrivals.follow(serde_json::from_value(receipt["id"].clone()).unwrap());

    let (status, _) = poll(&router, PATH, (&token, now), &upload(now, 3)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "a gap");
    let early = tokio::time::timeout(Duration::ZERO, follower.wait(NEXT_READ)).await;
    assert!(early.is_err(), "a refused upload wakes nobody");

    let (status, _) = poll(&router, PATH, (&token, now), &upload(now, 2)).await;
    assert_eq!(status, StatusCode::OK);
    tokio::time::timeout(Duration::from_secs(10), follower.wait(NEXT_READ))
        .await
        .expect("the follower wakes before its next timed read");
}
