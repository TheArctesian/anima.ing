//! Grok as a third source of the counts (AU-20; K8 Section 4, K2 1020-1039, migration 1025).

use serde_json::json;
use sqlx::PgPool;

use super::{Pusher, counts, entry, tokens, usage};
use crate::daemon::harness::{Daemons, PVE_01, pushing_now};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn au_20_a_grok_session_is_kept_and_given_as_grok_with_no_estimate(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let today = now.date_naive();
    let pve = Pusher::new(&daemons, PVE_01, now).await;
    pve.reading(json!([
        entry(
            ("grok", "019d6f2a-5b3c-7e41-9a8d-1c2e3f4a5b6c"),
            today,
            (2, 1),
            json!([tokens("grok-4.7-build", [18_370, 80, 1_600, 30])])
        ),
        entry(
            ("claude_code", "a"),
            today,
            (1, 0),
            json!([tokens("claude-opus-4-5", [1_000_000, 0, 0, 0])])
        ),
    ]))
    .await;

    let grok = usage(&daemons, json!({ "source": "GROK" }), &["SOURCE", "MODEL"]).await;
    let rows = grok["rows"].as_array().unwrap_or_else(|| panic!("{grok}"));
    assert_eq!(rows.len(), 1, "only the Grok session: {grok}");
    let row = &rows[0];
    assert_eq!(row["source"], "GROK");
    assert_eq!(row["model"], "grok-4.7-build");
    assert_eq!(counts(row), [2.0, 1.0, 18_370.0, 80.0, 1_600.0, 30.0, 1.0]);
    assert_eq!(
        row["estimatedCostUsd"],
        json!(null),
        "Grok has no public price here"
    );
    assert_eq!(row["unpricedTokens"], 20_080.0);

    let by_source = usage(&daemons, json!({}), &["SOURCE"]).await;
    let sources: Vec<&serde_json::Value> = by_source["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("{by_source}"))
        .iter()
        .map(|row| &row["source"])
        .collect();
    assert_eq!(sources, [&json!("CLAUDE_CODE"), &json!("GROK")]);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn au_20_the_tables_take_the_source_grok_and_refuse_an_unknown_one(pool: PgPool) {
    let device: uuid::Uuid = sqlx::query_scalar("select id from devices.devices limit 1")
        .fetch_one(&pool)
        .await
        .expect("a device of the fixture");
    let account = |source: &'static str| {
        sqlx::query(
            "insert into agent_usage.accounts (device_id, source, key, reported_at)
             values ($1, $2, repeat('a', 64), now())",
        )
        .bind(device)
        .bind(source)
    };
    account("grok")
        .execute(&pool)
        .await
        .expect("grok is a source");
    assert!(account("gemini_cli").execute(&pool).await.is_err());
    let session = |source: &'static str| {
        sqlx::query(
            "insert into agent_usage.sessions (device_id, source, external_id, started_at, ended_at)
             values ($1, $2, 's1', now(), now())",
        )
        .bind(device)
        .bind(source)
    };
    session("grok")
        .execute(&pool)
        .await
        .expect("grok is a source");
    assert!(session("gemini_cli").execute(&pool).await.is_err());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn au_21_a_grok_account_is_kept_with_its_weekly_plan_limit(pool: PgPool) {
    use super::accounts::{ACCOUNTS, SHARED, push};

    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let pve = Pusher::new(&daemons, PVE_01, now).await;
    let grok = json!({ "source": "grok", "key": SHARED, "address": "person@example.com",
        "limits": [{ "window": "weekly", "usedPercent": 37, "resetsAt": "2026-12-21T00:00:00Z", "reached": false }] });
    assert_eq!(
        push(&pve, 0, json!([grok])).await.0,
        axum::http::StatusCode::OK
    );
    let answer = daemons.operate(ACCOUNTS, json!({})).await;
    let accounts = answer["data"]["agentUsage"]["accounts"]
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"));
    assert_eq!(accounts.len(), 1, "{answer}");
    assert_eq!(accounts[0]["source"], "GROK");
    assert_eq!(accounts[0]["plan"], json!(null), "Grok states no plan name");
    let limit = &accounts[0]["limits"][0];
    assert_eq!(limit["window"], "weekly");
    assert_eq!(limit["usedPercent"], 37);
    assert_eq!(limit["reached"], false);
}
