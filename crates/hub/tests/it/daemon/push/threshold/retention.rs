use std::{sync::Arc, time::Duration};

use anima_hub::{
    clock::FixedClock,
    fleet::{events::Bus, metrics::spawn_stale_watch},
};
use axum::http::StatusCode;
use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::{Daemons, PVE_01, configured, configured_kind, pushing_now, sealed, slots};
use crate::daemon::batches::{batch, point};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_prunes_only_fenced_generations_and_never_refills_after_clock_rollback(
    pool: PgPool,
) {
    let start = pushing_now(&pool)
        .await
        .duration_trunc(TimeDelta::minutes(1))
        .unwrap();
    let daemons = Daemons::at(&pool, start).await;
    let token = daemons.token_for(PVE_01).await;
    let cpu = configured(&pool, start).await;
    let memory = configured_kind(&pool, ("memory_percent", start)).await;
    let endpoint = start + TimeDelta::seconds(10);
    daemons.clock.advance(TimeDelta::seconds(10));
    push_both(&daemons, &token, endpoint, 50.0).await;
    assert_eq!(slots(&pool, cpu).await, 1);
    assert_eq!(slots(&pool, memory).await, 1);

    let late = start + TimeDelta::minutes(8);
    assert!(sealed(&pool, cpu, late).await.is_some());
    assert_eq!(slots(&pool, cpu).await, 0);
    assert_eq!(slots(&pool, memory).await, 1);

    // The push observes time before the CPU seal. It cannot refill CPU or replace memory.
    daemons.clock.advance(TimeDelta::seconds(10));
    push_both(&daemons, &token, endpoint, 90.0).await;
    assert_eq!(slots(&pool, cpu).await, 0);
    let amount: i32 =
        sqlx::query_scalar("SELECT value FROM metrics.threshold_slots WHERE generation = $1")
            .bind(memory)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(amount, 500_000);

    // Idle expiry advances memory's own clock fence before removing its last slot.
    expire_without_a_push(&pool, memory, late).await;
    push_both(&daemons, &token, endpoint, 90.0).await;
    assert_eq!(slots(&pool, memory).await, 0);
}

async fn expire_without_a_push(pool: &PgPool, generation: Uuid, now: DateTime<Utc>) {
    let watch = spawn_stale_watch(pool.clone(), Bus::new(16), Arc::new(FixedClock(now)));
    let pruned = tokio::time::timeout(Duration::from_secs(3), async {
        while slots(pool, generation).await != 0 {
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await;
    watch.abort();
    pruned.expect("the generation expires under its own fence");
}

async fn push_both(daemons: &Daemons, token: &str, endpoint: DateTime<Utc>, value: f64) {
    let payload = batch(
        PVE_01,
        json!([{ "kind": "cpu_percent" }, { "kind": "memory_percent" }]),
        vec![point(endpoint, json!([value, value]))],
    );
    let (status, answer) = daemons.push(token, &payload).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{answer}");
}
