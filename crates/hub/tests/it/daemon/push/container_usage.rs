//! The signed K8 push owns the latest observation and the Hub receipt time.

use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{DOCKER_HOST, Daemons, PVE_01, cpu_batch, pushing_now, samples_of};
use crate::daemon::batches::time;

async fn stored(db: &PgPool) -> Option<(DateTime<Utc>, DateTime<Utc>, Value)> {
    sqlx::query_as(
        "SELECT sample_at, received_at, items FROM metrics.container_usage WHERE device_id = $1::uuid",
    )
    .bind(PVE_01)
    .fetch_optional(db)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn k8_only_a_newer_valid_device_sample_replaces_the_last_observation(pool: PgPool) {
    let first = pushing_now(&pool).await;
    let previous = first - TimeDelta::seconds(10);
    let daemons = Daemons::at(&pool, first).await;
    let token = daemons.token_for(PVE_01).await;
    let other_token = daemons.token_for(DOCKER_HOST).await;
    let item = json!({
        "id": "a".repeat(64),
        "cpuPercent": 1.15,
        "memoryBytes": 23,
        "memoryLimitBytes": null,
    });
    let mut batch = cpu_batch(PVE_01, first, 5.0);
    batch["containers"] = json!({ "at": time(previous), "items": [item] });
    assert_eq!(
        daemons.push(&other_token, &batch).await.0,
        StatusCode::FORBIDDEN
    );
    assert!(stored(&pool).await.is_none());

    assert_eq!(daemons.push(&token, &batch).await.0, StatusCode::NO_CONTENT);
    let expected = Some((previous, first, json!([item])));
    assert_eq!(stored(&pool).await, expected);

    for (offset, observation) in [
        (10, None),
        (20, Some(previous)),
        (30, Some(previous - TimeDelta::seconds(10))),
    ] {
        daemons.clock.advance(TimeDelta::seconds(10));
        let mut batch = cpu_batch(PVE_01, first + TimeDelta::seconds(offset), 6.0);
        if let Some(at) = observation {
            batch["containers"] = json!({ "at": time(at), "items": [] });
        }
        assert_eq!(daemons.push(&token, &batch).await.0, StatusCode::NO_CONTENT);
        assert_eq!(stored(&pool).await, expected);
    }

    let latest = first + TimeDelta::seconds(40);
    daemons.clock.advance(TimeDelta::seconds(10));
    let mut batch = cpu_batch(PVE_01, latest, 7.0);
    batch["containers"] = json!({ "at": time(latest), "items": [{}] });
    let count = samples_of(&pool, PVE_01).await;
    assert_eq!(
        daemons.push(&token, &batch).await.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(samples_of(&pool, PVE_01).await, count);
    assert_eq!(stored(&pool).await, expected);

    batch["containers"]["items"] = json!([]);
    assert_eq!(daemons.push(&token, &batch).await.0, StatusCode::NO_CONTENT);
    assert_eq!(stored(&pool).await, Some((latest, latest, json!([]))));
}

/// H180 negative control, not a guard: the stored latest observation names no enrollment. A new
/// enrollment of the device keeps the stored sample of the replaced one, and a sample of the
/// successor with an earlier time does not replace it. The test reads the store only, not
/// `Container.use`. Change this test when the latest sample is bound to the enrollment (follow-up
/// T3 of `docs/research/hosting/h180-observability-gaps.md`).
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h180_a_new_enrollment_keeps_the_old_sample_and_an_earlier_clock_cannot_replace_it(
    pool: PgPool,
) {
    let first = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, first).await;
    let replaced = daemons.token_for(PVE_01).await;
    let item = json!({ "id": "a".repeat(64), "cpuPercent": 1.15, "memoryBytes": 23, "memoryLimitBytes": null });
    let mut batch = cpu_batch(PVE_01, first, 5.0);
    batch["containers"] = json!({ "at": time(first), "items": [item] });
    assert_eq!(
        daemons.push(&replaced, &batch).await.0,
        StatusCode::NO_CONTENT
    );
    let kept = Some((first, first, json!([item])));

    let successor = daemons.token_for(PVE_01).await;
    assert_ne!(replaced, successor);
    assert_eq!(stored(&pool).await, kept);
    // The successor reports 100 seconds later, with a sample time before the stored one.
    daemons.clock.advance(TimeDelta::seconds(100));
    let mut batch = cpu_batch(PVE_01, first + TimeDelta::seconds(100), 6.0);
    let behind = first - TimeDelta::seconds(10);
    batch["containers"] = json!({ "at": time(behind), "items": [] });
    assert_eq!(
        daemons.push(&successor, &batch).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(stored(&pool).await, kept);
}
