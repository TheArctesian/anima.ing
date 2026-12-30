//! Only the person's own clients read an account's address, and no log holds one (THR-149).

use anima_hub::fleet::events::process_log;
use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::accounts::{ACCOUNTS, ADDRESS, Capture, SHARED, account, push};
use super::{Pusher, read_key};
use crate::daemon::harness::{Daemons, PVE_01, pushing_now};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn thr_149_an_api_key_reads_the_accounts_but_not_their_address(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let pusher = Pusher::new(&daemons, PVE_01, now).await;
    assert_eq!(
        push(&pusher, 0, json!([account(SHARED, 20)])).await.0,
        StatusCode::OK
    );
    let key = read_key(&daemons, now).await;

    let without = "query { agentUsage { accounts { key plan limits { window } } } }";
    let answer = daemons.graphql(Some(&key), without, json!({})).await;
    assert!(answer["errors"].is_null(), "{answer}");
    assert_eq!(answer["data"]["agentUsage"]["accounts"][0]["key"], SHARED);

    let answer = daemons.graphql(Some(&key), ACCOUNTS, json!({})).await;
    assert!(answer["errors"].is_null(), "{answer}");
    assert_eq!(
        answer["data"]["agentUsage"]["accounts"][0]["address"],
        Value::Null
    );
    assert!(!answer.to_string().contains(ADDRESS), "{answer}");

    let answer = daemons.operate(ACCOUNTS, json!({})).await;
    assert_eq!(
        answer["data"]["agentUsage"]["accounts"][0]["address"],
        ADDRESS
    );
}

/// THR-149 point 7.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn thr_149_a_refused_write_logs_no_address(pool: PgPool) {
    sqlx::query(
        "ALTER TABLE agent_usage.accounts ADD CONSTRAINT test_refuses \
         CHECK (address NOT LIKE 'person-%')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let capture = Capture::default();
    let writer = capture.clone();
    let log = process_log::subscriber("trace", move || writer.clone()).unwrap();
    // A second dispatcher keeps another test thread from caching these callsites as disabled.
    let _second = tracing::Dispatch::new(tracing::subscriber::NoSubscriber::default());
    let _default = tracing::subscriber::set_default(log);
    tracing::callsite::rebuild_interest_cache();
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let pusher = Pusher::new(&daemons, PVE_01, now).await;

    let (status, _) = push(&pusher, 0, json!([account(SHARED, 20)])).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    tracing::error!("capture control line");

    let text = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
    assert!(
        text.contains("capture control line"),
        "the log was captured"
    );
    assert!(
        text.contains("the agent usage cannot be stored"),
        "the refused write was logged: {text}"
    );
    assert!(!text.contains("person-9b2e"), "an address reached the log");
}
