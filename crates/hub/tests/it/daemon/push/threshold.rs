//! H125: exact evidence from the real signed K8 entry, with no production enrollment.

use anima_hub::{
    clock::FixedClock,
    fleet::metrics::{ThresholdMetric, ThresholdWindow, seal_threshold_window},
    ids::DeviceId,
};
use axum::http::StatusCode;
use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::{Daemons, PVE_01, cpu_batch, pushing_now};

mod authority_read;
mod decisions;
mod identity;
mod retention;

fn device() -> DeviceId {
    PVE_01.parse().unwrap()
}

async fn configured(pool: &PgPool, start: DateTime<Utc>) -> Uuid {
    configured_kind(pool, ("cpu_percent", start)).await
}

async fn configured_kind(pool: &PgPool, (kind, start): (&str, DateTime<Utc>)) -> Uuid {
    let generation = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO metrics.threshold_sources
            (device_id, kind, generation, device_generation, enrollment_generation,
             profile, enabled_at, clock_floor)
         SELECT d.id, $4, $2, d.threshold_source_generation,
                a.threshold_enrollment_generation, 'disposable', $3, $3
           FROM devices.devices d JOIN metrics.daemons a ON a.device_id = d.id WHERE d.id = $1",
    )
    .bind(device())
    .bind(generation)
    .bind(start)
    .bind(kind)
    .execute(pool)
    .await
    .unwrap();
    generation
}

async fn sealed(pool: &PgPool, generation: Uuid, at: DateTime<Utc>) -> Option<ThresholdWindow> {
    let mut tx = pool.begin().await.unwrap();
    let window = seal_threshold_window(
        &mut tx,
        (device(), ThresholdMetric::Cpu),
        (generation, &FixedClock(at)),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    window
}

async fn push(daemons: &Daemons, token: &str, at: DateTime<Utc>, value: f64) {
    assert_eq!(
        daemons.push(token, &cpu_batch(PVE_01, at, value)).await.0,
        StatusCode::NO_CONTENT
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_seals_only_exact_ten_second_endpoints(pool: PgPool) {
    let start = pushing_now(&pool)
        .await
        .duration_trunc(TimeDelta::minutes(1))
        .unwrap();
    let daemons = Daemons::at(&pool, start).await;
    let token = daemons.token_for(PVE_01).await;
    let generation = configured(&pool, start).await;
    // Ends at activation, so it belongs to the prior collection generation's time range.
    push(&daemons, &token, start, 100.0).await;
    for slot in 1..=18 {
        daemons.clock.advance(TimeDelta::seconds(10));
        let at = start + TimeDelta::seconds(10 * slot);
        // One missing point in the middle minute, and one unavailable slot from the future.
        if slot == 8 {
            push(&daemons, &token, at + TimeDelta::seconds(10), 100.0).await;
        } else {
            push(&daemons, &token, at, 75.0).await;
        }
    }
    let end = start + TimeDelta::minutes(3);
    assert!(
        sealed(&pool, generation, end + TimeDelta::seconds(19))
            .await
            .is_none()
    );
    daemons.clock.advance(TimeDelta::seconds(20));
    let observed = sealed(&pool, generation, end + TimeDelta::seconds(20))
        .await
        .unwrap();
    assert_eq!(observed.ends_at, end);
    assert_eq!(observed.observed_slots, 17);
    assert_eq!(
        observed.minute_sums,
        [Some(4_500_000), None, Some(4_500_000)]
    );
    let late = start + TimeDelta::seconds(80);
    push(&daemons, &token, late, 100.0).await;
    let graphed: f64 = sqlx::query_scalar(
        "SELECT sample.value FROM metrics.samples AS sample JOIN metrics.series AS series ON sample.series_id = series.id
         WHERE series.device_id = $1 AND series.kind = 'cpu_percent' AND sample.at = $2",
    )
    .bind(device())
    .bind(late)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!((graphed - 100.0).abs() < f64::EPSILON);
    assert_eq!(
        sealed(&pool, generation, end + TimeDelta::seconds(20)).await,
        Some(observed)
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_never_revives_an_exact_scope_after_source_switch_or_reenrollment(
    pool: PgPool,
) {
    let start = pushing_now(&pool)
        .await
        .duration_trunc(TimeDelta::minutes(1))
        .unwrap();
    let daemons = Daemons::at(&pool, start).await;
    let token = daemons.token_for(PVE_01).await;
    let original = configured(&pool, start).await;
    daemons.clock.advance(TimeDelta::seconds(10));
    push(&daemons, &token, start + TimeDelta::seconds(10), 75.0).await;
    for source in ["ssh", "daemon"] {
        sqlx::query("UPDATE devices.devices SET metrics_source = $2 WHERE id = $1")
            .bind(device())
            .bind(source)
            .execute(&pool)
            .await
            .unwrap();
    }
    daemons.clock.advance(TimeDelta::seconds(10));
    push(&daemons, &token, start + TimeDelta::seconds(20), 75.0).await;
    assert_eq!(slots(&pool, original).await, 1);
    assert!(
        sealed(&pool, original, start + TimeDelta::seconds(200))
            .await
            .is_none()
    );

    sqlx::query("DELETE FROM metrics.threshold_sources WHERE device_id = $1")
        .bind(device())
        .execute(&pool)
        .await
        .unwrap();
    let replacement = configured(&pool, start).await;
    let new_token = daemons.token_for(PVE_01).await;
    daemons.clock.advance(TimeDelta::seconds(10));
    push(&daemons, &new_token, start + TimeDelta::seconds(30), 75.0).await;
    assert_eq!(slots(&pool, replacement).await, 0);
    assert!(
        sealed(&pool, replacement, start + TimeDelta::seconds(200))
            .await
            .is_none()
    );
}

async fn slots(pool: &PgPool, generation: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM metrics.threshold_slots WHERE generation = $1")
        .bind(generation)
        .fetch_one(pool)
        .await
        .unwrap()
}
