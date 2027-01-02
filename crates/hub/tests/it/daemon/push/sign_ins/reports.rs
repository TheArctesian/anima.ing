//! The report of the sign-in states (K8 Section 14.2): only a greater revision replaces it, a
//! sign-out on the node deletes the copy that came from that node only, and `unknown` keeps it.

use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{SOURCES, copied_with};
use crate::daemon::{
    batches::cpu_batch,
    harness::{DOCKER_HOST, Daemons, PVE_01, pushing_now, refusal},
};

fn report(revision: i64, rows: &[(&str, &str, &str)]) -> Value {
    let programs: Vec<Value> = rows
        .iter()
        .map(|(program, state, copy)| json!({ "program": program, "state": state, "copy": copy }))
        .collect();
    json!({ "revision": revision, "programs": programs })
}

/// Pushes `report` from `device`; the `signIns` member of `Accepted`.
async fn reported(
    daemons: &Daemons,
    token: &str,
    (device, now): (&str, DateTime<Utc>),
    report: Value,
) -> Value {
    let mut batch = cpu_batch(device, now, 5.0);
    batch["signIns"] = report;
    let (status, body) = daemons.push(token, &batch).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    serde_json::from_str::<Value>(&body).unwrap()["signIns"].clone()
}

async fn copies(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM bots.agent_account_values")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_264_a_sign_out_on_the_node_deletes_only_the_copy_from_that_node(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::served(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let other = daemons.token_for(DOCKER_HOST).await;
    let copied = copied_with(&daemons, &token, "codex", "sent").await;
    assert!(copied["errors"].is_null(), "{copied}");

    let elsewhere = report(1, &[("codex", "signed_out", "off")]);
    reported(&daemons, &other, (DOCKER_HOST, now), elsewhere).await;
    assert_eq!(
        copies(&pool).await,
        1,
        "a sign-out on a different node keeps it"
    );
    let unknown = report(1, &[("codex", "unknown", "permitted")]);
    assert_eq!(
        reported(&daemons, &token, (PVE_01, now), unknown).await,
        json!({ "revision": 1 })
    );
    assert_eq!(
        copies(&pool).await,
        1,
        "a status command that failed is not a sign-out"
    );

    let different = report(2, &[("claude_code", "signed_out", "off")]);
    assert_eq!(
        reported(&daemons, &token, (PVE_01, now), different).await,
        json!({ "revision": 2 })
    );
    assert_eq!(
        copies(&pool).await,
        1,
        "a sign-out of a different program keeps it"
    );

    let out = report(3, &[("codex", "signed_out", "permitted")]);
    assert_eq!(
        reported(&daemons, &token, (PVE_01, now), out).await,
        json!({ "revision": 3 })
    );
    assert_eq!(copies(&pool).await, 0);
    let cause: String = sqlx::query_scalar(
        "SELECT change->>'cause' FROM events.audit_log \
         WHERE change->>'action' = 'agent.sign_in.remove'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(cause, "signed_out");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn k8_14_2_only_a_greater_revision_replaces_the_report(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::served(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let first = report(
        3,
        &[
            ("codex", "signed_in", "permitted"),
            ("aider", "signed_in", "off"),
        ],
    );
    assert_eq!(
        reported(&daemons, &token, (PVE_01, now), first).await,
        json!({ "revision": 3 })
    );
    let older = report(2, &[("claude_code", "signed_out", "off")]);
    assert_eq!(
        reported(&daemons, &token, (PVE_01, now), older).await,
        json!({ "revision": 3 })
    );

    let read = daemons.operate(SOURCES, json!({})).await;
    assert!(read["errors"].is_null(), "{read}");
    let rows = read["data"]["agentSignInSources"].as_array().unwrap();
    assert_eq!(
        rows.len(),
        1,
        "the program the hub does not know is dropped: {read}"
    );
    assert_eq!(
        (
            &rows[0]["deviceId"],
            &rows[0]["program"],
            &rows[0]["state"],
            &rows[0]["copy"]
        ),
        (
            &json!(PVE_01),
            &json!("codex"),
            &json!("SIGNED_IN"),
            &json!("PERMITTED")
        )
    );
    let none = daemons
        .operate(SOURCES, json!({ "program": "claude_code" }))
        .await;
    assert_eq!(none["data"]["agentSignInSources"], json!([]), "{none}");

    let mut broken = cpu_batch(PVE_01, now, 5.0);
    broken["signIns"] = report(4, &[("codex", "logged_in", "off")]);
    let (status, body) = daemons.push(&token, &broken).await;
    assert_eq!(
        (status, body),
        (StatusCode::BAD_REQUEST, refusal("MALFORMED"))
    );
}
