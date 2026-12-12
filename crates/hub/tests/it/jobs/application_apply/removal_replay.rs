use anima_hub::ids::DeviceId;
use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::{APPLICATION, PVE_01, Work};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h107_historical_retain_receipt_replays_with_its_original_ack(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let device: DeviceId = PVE_01.parse().unwrap();
    let id = Uuid::now_v7();
    let finished = work.now() - TimeDelta::seconds(10);
    let result = json!({
        "outcome": "succeeded", "seconds": 5, "cause": null,
        "cleanup": {"isolation": "none", "checkout": "none", "secrets": "none", "keychain": "none"},
        "removed": {
            "containers": {"count": 1, "bytes": 0}, "networks": {"count": 1, "bytes": 0},
            "volumes": {"count": 2, "bytes": 0}
        }
    });
    sqlx::query(
        "INSERT INTO jobs.jobs (id, kind, work_type, machine_id, last_device_id, parameters,
                limit_seconds, limit_idle_seconds, limit_memory_bytes, limit_disk_bytes,
                limit_orphan_seconds, state, attempt, result, created_at, state_changed_at, ended_at)
         VALUES ($1, 'host', 'application_remove', $2, $2, $3, 30, 1, 1, 1, 1, 'done', 1, $4,
                 $5 - interval '5 seconds', $5, $5)",
    )
    .bind(id)
    .bind(device)
    .bind(json!({"application": APPLICATION, "volumes": false, "images": false}))
    .bind(&result)
    .bind(finished)
    .execute(&pool)
    .await
    .unwrap();

    let mut report = json!({"id": id, "attempt": 1, "state": "done", "result": result});
    let (status, ack) = work.report(&daemon, &report).await;
    assert_eq!(status, StatusCode::OK, "{ack}");
    assert_eq!(
        ack,
        json!({"lease":{"until": finished}, "stop": null, "logEnd": 0})
    );

    report["result"]["removed"]["containers"]["count"] = json!(2);
    let (status, refused) = work.report(&daemon, &report).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(refused, json!({"error":"NOT_HOLDER"}));
}
