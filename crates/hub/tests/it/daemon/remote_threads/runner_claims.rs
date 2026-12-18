//! A claim of the thread runner offers no regular work: its switch is always off and it holds no
//! job. It must not write the machine record, or it would turn off the stored "takes work" switch
//! (USE-004) that a start with no person present needs (OD-THR150 B).

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::session_starts::ready;
use super::{PROJECT, post};
use crate::daemon::harness::PVE_01;

fn claim(switch: &str, threads: bool) -> Value {
    let mut body = json!({
        "device": PVE_01, "switch": switch, "types": [], "kinds": [], "os": "linux",
        "architecture": "x86_64", "free": {"slots": 1, "memoryBytes": 0, "diskBytes": 0}
    });
    if threads {
        body["threads"] = json!("on");
        body["types"] = json!(["agent_thread"]);
        body["kinds"] = json!(["person"]);
        body["threadTargets"] =
            json!([{"project": PROJECT, "folder": "/var/code/example", "program": "codex"}]);
    }
    body
}

async fn stored(pool: &PgPool) -> String {
    sqlx::query_scalar("SELECT switch FROM jobs.machines WHERE device_id = $1::uuid")
        .bind(PVE_01)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn a_claim_of_the_thread_runner_keeps_the_stored_takes_work_switch(pool: PgPool) {
    let (daemons, token) = ready(&pool, "on").await;
    assert_eq!(stored(&pool).await, "on");

    let (status, _) = post(&daemons, &token, "/work/v1/claim", claim("off", true)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        stored(&pool).await,
        "on",
        "the runner's claim must not turn off takes work"
    );

    let (status, _) = post(&daemons, &token, "/work/v1/claim", claim("off", false)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        stored(&pool).await,
        "off",
        "the work runner's own claim still sets the switch"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn ordinary_work_does_not_withdraw_or_extend_a_code_offer(pool: PgPool) {
    let (daemons, token) = ready(&pool, "on").await;
    let read = || async {
        sqlx::query_as::<_, (bool, Value, chrono::DateTime<chrono::Utc>)>(
            "SELECT enabled, pairs, expires_at FROM agent_threads.start_offers WHERE device_id = $1::uuid",
        )
        .bind(PVE_01)
        .fetch_one(&pool)
        .await
        .unwrap()
    };
    let (status, _) = post(&daemons, &token, "/work/v1/claim", claim("off", true)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let original = read().await;
    assert!(original.0);
    assert_eq!(original.1, claim("off", true)["threadTargets"]);
    let (status, _) = post(&daemons, &token, "/work/v1/claim", claim("on", false)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(read().await, original);
    let mut off = claim("off", false);
    off["threads"] = json!("off");
    let (status, _) = post(&daemons, &token, "/work/v1/claim", off).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let revoked = read().await;
    assert!(!revoked.0);
    assert_eq!(revoked.1, json!([]));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn model_ids_are_visible_only_for_a_fresh_explicit_offer(pool: PgPool) {
    let (hub, token) = ready(&pool, "on").await;
    let read = || async {
        let result = hub
            .operate(
                "query($id:ID!){ agentThreadLocalModels(device:$id) }",
                json!({"id":PVE_01}),
            )
            .await;
        result["data"]["agentThreadLocalModels"].clone()
    };
    assert_eq!(read().await, json!([]));
    let mut offer = claim("off", true);
    offer["threadModels"] = json!([
        "@ollama/fixture:7b",
        "@lmstudio/fixture",
        "@local/8080/org/model"
    ]);
    let route = "/work/v1/claim";
    assert_eq!(
        post(&hub, &token, route, offer.clone()).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(read().await, offer["threadModels"]);
    assert_eq!(
        post(&hub, &token, route, claim("off", true)).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(read().await, json!([]));
    assert_eq!(
        post(&hub, &token, route, offer).await.0,
        StatusCode::NO_CONTENT
    );
    sqlx::query("UPDATE agent_threads.start_offers SET expires_at = clock_timestamp() WHERE device_id=$1::uuid")
        .bind(PVE_01).execute(&pool).await.unwrap();
    assert_eq!(read().await, json!([]));
}
