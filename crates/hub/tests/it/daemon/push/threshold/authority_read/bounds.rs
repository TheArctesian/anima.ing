//! Threshold query shape and per-Hub permits are enforced before projection.

use std::time::Duration;

use serde_json::json;
use sqlx::{PgPool, postgres::PgPoolOptions};

use super::{Daemons, PVE_01, READ, bind_profile, configured, error, pushing_now};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_read_rejects_mixed_repeated_and_amplified_operations(pool: PgPool) {
    let daemons = Daemons::at(&pool, pushing_now(&pool).await).await;
    for query in [
        "{ me { username } deviceThresholdAlerts(deviceId: \"stray\") { id } }",
        "{ first: deviceThresholdAlerts(deviceId: \"stray\") { id } second: deviceThresholdAlerts(deviceId: \"stray\") { id } }",
        "query { ...Threshold } fragment Threshold on Query { deviceThresholdAlerts(deviceId: \"stray\") { id } }",
    ] {
        let reply = daemons.operate(query, json!({})).await;
        assert_eq!(error(&reply).1, "VALIDATION", "{reply}");
        assert!(error(&reply).0.contains("bounded threshold"), "{reply}");
    }
    let overlong = "a".repeat(33);
    let query = format!("{{ {overlong}: deviceThresholdAlerts(deviceId: \"stray\") {{ id }} }}");
    let reply = daemons.operate(&query, json!({})).await;
    assert!(error(&reply).0.contains("bounded threshold"), "{reply}");
    let aliases = (1..=48)
        .map(|number| format!("alias{number}: id"))
        .collect::<Vec<_>>()
        .join(" ");
    let query = format!("{{ deviceThresholdAlerts(deviceId: \"stray\") {{ {aliases} }} }}");
    let reply = daemons.operate(&query, json!({})).await;
    assert!(error(&reply).0.contains("bounded threshold"), "{reply}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_read_limits_concurrent_projections_of_one_hub(pool: PgPool) {
    let expanded = PgPoolOptions::new()
        .max_connections(12)
        .connect_with(pool.connect_options().as_ref().clone())
        .await
        .unwrap();
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&expanded, now).await;
    daemons.token_for(PVE_01).await;
    let source = configured(&pool, now).await;
    bind_profile(&pool, source).await;
    let mut barrier = pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE metrics.threshold_fixture_profiles IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *barrier)
        .await
        .unwrap();

    let mut waiting = Vec::new();
    for _ in 0..4 {
        let daemons = daemons.clone();
        waiting.push(tokio::spawn(async move {
            daemons.operate(READ, json!({ "id": PVE_01 })).await
        }));
    }
    wait_for_consumed_permits(&pool).await;
    let refused = daemons.operate(READ, json!({ "id": PVE_01 })).await;
    assert_eq!(error(&refused).1, "CONFLICT", "{refused}");
    assert!(error(&refused).0.contains("Too many threshold"));
    barrier.commit().await.unwrap();
    for task in waiting {
        let result = task.await.unwrap();
        assert_eq!(
            result["data"]["deviceThresholdAlerts"],
            json!([]),
            "{result}"
        );
    }
}

async fn wait_for_consumed_permits(pool: &PgPool) {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let blocked: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM pg_stat_activity
                 WHERE datname = current_database() AND wait_event_type = 'Lock'",
            )
            .fetch_one(pool)
            .await
            .unwrap();
            if blocked == 4 {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("four scoped projections were waiting on their locks");
}
