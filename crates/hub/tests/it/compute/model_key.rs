//! The model key through K1: the hub makes the value, the operator reads, rotates and revokes it
//! (L1-9, model-request Section 3.1, R-539).

mod ownership;

use std::time::Duration;

use anima_hub::fleet::{
    compute::model_key,
    events::{Bus, ClientAddr, Operator, Trail},
};
use axum::{body::Body, http::Request};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::hub::{Hub, error, set_operator, start, test_vault};

const REVEAL: &str = "mutation { revealModelKey { version value } }";
const ROTATE: &str = "mutation { rotateModelKey { version createdAt previousEndsAt } }";
const REVOKE: &str = "mutation { revokeModelKey { version createdAt previousEndsAt } }";
const SHOW: &str = "{ modelKey { version createdAt previousEndsAt } }";

async fn signed_in(pool: &PgPool) -> (Hub, String) {
    set_operator(pool).await;
    let hub = Hub::new(pool, start());
    let login = hub.token().await;
    (hub, login)
}

async fn revealed(hub: &Hub, login: &str) -> (i64, String) {
    let answer = hub.post(Some(login), REVEAL, json!({})).await;
    let key = &answer["data"]["revealModelKey"];
    let value = key["value"].as_str().expect("the reveal returns a value");
    (key["version"].as_i64().unwrap(), value.to_owned())
}

fn ends_at(answer: &Value, field: &str) -> Option<DateTime<Utc>> {
    answer["data"][field]["previousEndsAt"]
        .as_str()
        .map(|text| DateTime::parse_from_rfc3339(text).unwrap().to_utc())
}

async fn api_key(hub: &Hub, login: &str) -> String {
    let query = "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }";
    let input = json!({ "name": "script", "scope": "WRITE", "madeFor": "USER",
                        "expiresAt": start() + TimeDelta::days(30) });
    let made = hub
        .post(Some(login), query, json!({ "input": input }))
        .await;
    made["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap_or_else(|| panic!("{made}"))
        .to_owned()
}

async fn held_anywhere(pool: &PgPool, value: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM events.audit_log WHERE change::text LIKE '%' || $1 || '%') \
         + (SELECT count(*) FROM events.event_log WHERE message LIKE '%' || $1 || '%')",
    )
    .bind(value)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn l1_9_the_first_reveal_makes_version_one_and_writes_an_audit_entry_with_no_value(
    pool: PgPool,
) {
    let (hub, login) = signed_in(&pool).await;
    let before = hub.post(Some(&login), SHOW, json!({})).await;
    assert!(before["data"]["modelKey"].is_null(), "{before}");

    let (version, value) = revealed(&hub, &login).await;
    assert_eq!(version, 1);
    assert!(value.starts_with("anima-mk-"), "{value}");
    assert_eq!(value.len(), 52);
    assert_eq!(revealed(&hub, &login).await, (1, value.clone()));

    let shown = hub.post(Some(&login), SHOW, json!({})).await;
    assert_eq!(shown["data"]["modelKey"]["version"], 1, "{shown}");
    assert_eq!(ends_at(&shown, "modelKey"), None);
    assert!(!shown.to_string().contains(&value));

    let reveals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM events.audit_log WHERE action = 'reveal' \
         AND target_type = 'operational_key'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(reveals, 2);
    assert_eq!(held_anywhere(&pool, &value).await, 0);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn l1_9_a_rotation_makes_version_two_and_the_old_key_ends_in_one_hour(pool: PgPool) {
    let (hub, login) = signed_in(&pool).await;
    let (_, first) = revealed(&hub, &login).await;

    let rotated = hub.post(Some(&login), ROTATE, json!({})).await;
    assert_eq!(rotated["data"]["rotateModelKey"]["version"], 2, "{rotated}");
    assert_eq!(
        ends_at(&rotated, "rotateModelKey"),
        Some(start() + TimeDelta::hours(1))
    );
    let (version, second) = revealed(&hub, &login).await;
    assert_eq!(version, 2);
    assert_ne!(first, second);
    let shown = hub.post(Some(&login), SHOW, json!({})).await;
    assert_eq!(
        ends_at(&shown, "modelKey"),
        Some(start() + TimeDelta::hours(1))
    );
    assert_eq!(held_anywhere(&pool, &first).await, 0);
    assert_eq!(held_anywhere(&pool, &second).await, 0);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn l1_9_a_revoke_makes_a_new_version_with_no_overlap(pool: PgPool) {
    let (hub, login) = signed_in(&pool).await;
    revealed(&hub, &login).await;
    hub.post(Some(&login), ROTATE, json!({})).await;

    let revoked = hub.post(Some(&login), REVOKE, json!({})).await;
    assert_eq!(revoked["data"]["revokeModelKey"]["version"], 3, "{revoked}");
    assert_eq!(ends_at(&revoked, "revokeModelKey"), None);
    let states: Vec<(i32, String)> = sqlx::query_as(
        "SELECT number, state FROM credentials.operational_key_versions ORDER BY number",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        states,
        [
            (1, "superseded".to_owned()),
            (2, "revoked".to_owned()),
            (3, "active".to_owned())
        ]
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn l1_9_a_revoke_with_no_key_makes_the_first_one(pool: PgPool) {
    let (hub, login) = signed_in(&pool).await;
    let revoked = hub.post(Some(&login), REVOKE, json!({})).await;
    assert_eq!(revoked["data"]["revokeModelKey"]["version"], 1, "{revoked}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn l1_9_a_waiting_reveal_returns_the_version_the_writer_commits(pool: PgPool) {
    let (hub, login) = signed_in(&pool).await;
    let (_, mut previous) = revealed(&hub, &login).await;
    let vault = test_vault();
    let bus = Bus::new(4);
    for revoke in [false, true] {
        let mut writer = pool.begin().await.unwrap();
        let writer_pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
            .fetch_one(&mut *writer)
            .await
            .unwrap();
        let trail = Trail::new(
            &bus,
            (Operator::hub(), ClientAddr("127.0.0.1".parse().unwrap())),
            start(),
        );
        let committed = if revoke {
            model_key::revoke(&mut writer, &vault, trail).await
        } else {
            model_key::rotate(&mut writer, &vault, trail).await
        }
        .unwrap();

        let ((version, value), ()) = tokio::time::timeout(Duration::from_secs(10), async {
            tokio::join!(revealed(&hub, &login), async {
                wait_for_reveal_lock(&pool, writer_pid).await;
                writer.commit().await.unwrap();
            })
        })
        .await
        .expect("the reveal must wait on the writer and then finish");

        let (_, current) = revealed(&hub, &login).await;
        assert_eq!(version, i64::from(committed.version));
        assert!(value == current && value != previous);
        previous = current;
    }
}

async fn wait_for_reveal_lock(pool: &PgPool, writer_pid: i32) {
    loop {
        let waiting: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM pg_stat_activity WHERE datname = current_database()
             AND $1 = ANY(pg_blocking_pids(pid)))",
        )
        .bind(writer_pid)
        .fetch_one(pool)
        .await
        .unwrap();
        if waiting {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn l1_9_an_api_key_and_an_agent_cannot_reveal_or_change_the_key(pool: PgPool) {
    let (hub, login) = signed_in(&pool).await;
    let (_, value) = revealed(&hub, &login).await;
    let key = api_key(&hub, &login).await;
    for change in [REVEAL, ROTATE, REVOKE] {
        let refused = hub.post(Some(&key), change, json!({})).await;
        assert_eq!(error(&refused).1, "FORBIDDEN", "{change}: {refused}");
        assert!(!refused.to_string().contains(&value));
    }

    let body = json!({ "query": REVEAL }).to_string();
    let request = Request::post("/graphql")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {login}"))
        .header("anima-actor", "agent")
        .body(Body::from(body))
        .unwrap();
    let (_, text) = hub.send(request).await;
    let by_agent: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(error(&by_agent).1, "FORBIDDEN", "{by_agent}");
    assert!(!text.contains(&value));

    let reveals: i64 =
        sqlx::query_scalar("SELECT count(*) FROM events.audit_log WHERE action = 'reveal'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(reveals, 1, "only the operator's own reveal");
}
