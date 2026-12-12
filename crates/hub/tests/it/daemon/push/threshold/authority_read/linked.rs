//! A linked threshold read must retain its eligible parent through every awaited lock.

use std::time::Duration;

use anima_hub::clock::Clock as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{Daemons, PVE_01, READ, TimeDelta, bind_profile, configured, error, pushing_now};

const COMPUTER: &str = "disposable-threshold";
const PARENT: &str =
    "SELECT parent_id FROM access.api_tokens WHERE kind = 'command_line' AND computer = $1";

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_read_refuses_unlinked_persistent_cli(pool: PgPool) {
    let (daemons, linked) = linked_scope(&pool).await;
    assert_eq!(
        read(&daemons, &linked).await["data"]["deviceThresholdAlerts"],
        json!([])
    );
    sqlx::query(
        "UPDATE access.api_tokens SET parent_id = NULL, expires_at = NULL, idle_seconds = NULL
         WHERE computer = $1",
    )
    .bind(COMPUTER)
    .execute(&pool)
    .await
    .unwrap();
    let ordinary = daemons
        .graphql(Some(&linked), "{ me { username } }", json!({}))
        .await;
    assert!(ordinary["data"]["me"]["username"].is_string());
    assert_eq!(error(&read(&daemons, &linked).await).1, "NOT_FOUND");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_read_refuses_cli_when_its_parent_expires_during_the_lock(pool: PgPool) {
    assert_parent_lost_while_waiting(&pool, false).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_read_refuses_cli_when_its_parent_is_revoked_during_the_lock(pool: PgPool) {
    assert_parent_lost_while_waiting(&pool, true).await;
}

async fn assert_parent_lost_while_waiting(pool: &PgPool, revoke: bool) {
    let (daemons, linked) = linked_scope(pool).await;
    assert_eq!(
        read(&daemons, &linked).await["data"]["deviceThresholdAlerts"],
        json!([])
    );
    let parent: Uuid = sqlx::query_scalar(PARENT)
        .bind(COMPUTER)
        .fetch_one(pool)
        .await
        .unwrap();
    let clock = daemons.clock.clone();
    let mut tx = pool.begin().await.unwrap();
    if revoke {
        sqlx::query("DELETE FROM access.api_tokens WHERE id = $1")
            .bind(parent)
            .execute(&mut *tx)
            .await
            .unwrap();
    } else {
        sqlx::query("UPDATE access.api_tokens SET expires_at = $2 WHERE id = $1")
            .bind(parent)
            .bind(clock.now() + TimeDelta::seconds(5))
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    let waiting = tokio::spawn(async move { read(&daemons, &linked).await });
    await_parent_lock(pool).await;
    clock.advance(TimeDelta::seconds(6));
    tx.commit().await.unwrap();
    assert_eq!(error(&waiting.await.unwrap()).1, "NOT_FOUND");
}

async fn await_parent_lock(pool: &PgPool) {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let blocked: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity WHERE datname = current_database()
                    AND wait_event_type = 'Lock' AND query LIKE 'SELECT least(expires_at,%'
                    AND query LIKE '%FOR SHARE%')",
            )
            .fetch_one(pool)
            .await
            .unwrap();
            if blocked {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the read waited for the exact parent row");
}

async fn linked_scope(pool: &PgPool) -> (Daemons, String) {
    let start = pushing_now(pool).await;
    let daemons = Daemons::at(pool, start).await;
    daemons.token_for(PVE_01).await;
    let generation = configured(pool, start).await;
    bind_profile(pool, generation).await;
    let issued = daemons
        .operate(
            "mutation($computer: String!) { issueCommandLineToken(computer: $computer) { token } }",
            json!({ "computer": COMPUTER }),
        )
        .await;
    let linked = issued["data"]["issueCommandLineToken"]["token"]
        .as_str()
        .expect("linked CLI fixture")
        .to_owned();
    (daemons, linked)
}

async fn read(daemons: &Daemons, key: &str) -> Value {
    daemons
        .graphql(Some(key), READ, json!({ "id": PVE_01 }))
        .await
}
