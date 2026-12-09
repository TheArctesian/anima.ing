//! The pass-through read of a session (TH200, THR-288, K8 Section 13.2): an API key never reads
//! content, a node that is down gives a state, and the content reaches the person through the hub
//! with no table or log line holding it (LOG-007).

use std::{
    io,
    sync::{Arc, Mutex},
    time::Duration,
};

use anima_hub::fleet::events::process_log;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{list, listed, pushed, reference};
use crate::daemon::{
    batches::time,
    harness::{DOCKER_HOST, Daemons, PERMITTED, PVE_01, pushing_now},
};

/// Text that only the content of a session holds; no table and no log line may hold it.
pub(super) const MARKER: &str = "PRIVATE-session-text-7f3c";

pub(super) const READ: &str = "query($id: ID!, $after: String) { agentSessionContent(id: $id, after: $after) { \
    reference { id sessionId } state entries { sequence content } more } }";
const CREATE_KEY: &str =
    "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }";

pub(super) async fn daemon_post(
    daemons: &Daemons,
    path: &str,
    token: &str,
    body: &Value,
) -> (StatusCode, String) {
    let request = Request::post(path)
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {token}"))
        .body(Body::from(body.to_string()))
        .unwrap();
    daemons.send(request, PERMITTED).await
}

async fn read_key(daemons: &Daemons, now: DateTime<Utc>) -> String {
    let input = json!({ "name": "reader", "scope": "READ", "madeFor": "USER",
        "expiresAt": now + chrono::TimeDelta::days(30) });
    let made = daemons.operate(CREATE_KEY, json!({ "input": input })).await;
    made["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap_or_else(|| panic!("{made}"))
        .to_owned()
}

/// Every row of every table, as text, that holds `needle`.
pub(super) async fn rows_holding(pool: &PgPool, needle: &str) -> Vec<String> {
    let tables: Vec<(String, String)> = sqlx::query_as(
        "SELECT table_schema::text, table_name::text FROM information_schema.tables \
         WHERE table_type = 'BASE TABLE' \
         AND table_schema NOT IN ('pg_catalog', 'information_schema')",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let mut found = Vec::new();
    for (schema, table) in tables {
        let sql = format!(
            "SELECT count(*) FROM \"{schema}\".\"{table}\" t WHERE strpos(t::text, $1) > 0"
        );
        let count: i64 = sqlx::query_scalar(&sql)
            .bind(needle)
            .fetch_one(pool)
            .await
            .unwrap();
        if count > 0 {
            found.push(format!("{schema}.{table}"));
        }
    }
    found
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th200_an_api_key_lists_references_but_never_reads_content(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    pushed(
        &daemons,
        &token,
        (PVE_01, now),
        list(1, &[reference("a1", "github.com/acme/app", &time(now))]),
    )
    .await;
    let key = read_key(&daemons, now).await;

    let page = listed(&daemons, &key, json!({ "first": 50 })).await;
    let id = page["nodes"][0]["id"].clone();
    let refused = daemons.graphql(Some(&key), READ, json!({ "id": id })).await;
    assert_eq!(
        refused["errors"][0]["extensions"]["code"], "FORBIDDEN",
        "{refused}"
    );
    assert!(refused["data"].is_null() || refused["data"]["agentSessionContent"].is_null());

    let login = daemons.operate(READ, json!({ "id": id })).await;
    assert!(login["errors"].is_null(), "{login}");
    assert_eq!(login["data"]["agentSessionContent"]["state"], "NODE_DOWN");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_288_a_node_that_is_down_gives_the_state_and_no_error(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    pushed(
        &daemons,
        &token,
        (PVE_01, now),
        list(1, &[reference("a1", "github.com/acme/app", &time(now))]),
    )
    .await;
    let id =
        listed(&daemons, &daemons.operator, json!({ "first": 50 })).await["nodes"][0]["id"].clone();

    let answer = daemons.operate(READ, json!({ "id": id })).await;
    assert!(answer["errors"].is_null(), "{answer}");
    let content = &answer["data"]["agentSessionContent"];
    assert_eq!(content["state"], "NODE_DOWN");
    assert_eq!(content["entries"], json!([]));
    assert_eq!(content["reference"]["sessionId"], "a1");
    let unknown = daemons
        .operate(
            READ,
            json!({ "id": "0192f5c4-6f1e-4a3b-9c2d-5e8f1a2b3c4e" }),
        )
        .await;
    assert!(
        unknown["data"]["agentSessionContent"].is_null(),
        "{unknown}"
    );
}

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<u8>>>);

impl io::Write for Capture {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_288_content_passes_through_the_hub_and_no_table_or_log_line_holds_it(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    let _second = tracing::Dispatch::new(tracing::subscriber::NoSubscriber::default());
    let _default = tracing::subscriber::set_default(subscriber);
    tracing::callsite::rebuild_interest_cache();

    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    pushed(
        &daemons,
        &token,
        (PVE_01, now),
        list(1, &[reference("a1", "github.com/acme/app", &time(now))]),
    )
    .await;
    let id =
        listed(&daemons, &daemons.operator, json!({ "first": 50 })).await["nodes"][0]["id"].clone();

    let node = daemons.clone();
    let node_token = token.clone();
    let poll = tokio::spawn(async move {
        daemon_post(
            &node,
            "/daemon/v1/sessions/reads",
            &node_token,
            &json!({ "device": PVE_01 }),
        )
        .await
    });
    tokio::time::sleep(Duration::from_millis(200)).await;
    let person = daemons.clone();
    let reading = tokio::spawn(async move {
        person
            .operate(READ, json!({ "id": id, "after": "2" }))
            .await
    });

    let (status, body) = poll.await.unwrap();
    assert_eq!(status, StatusCode::OK, "{body}");
    let asked: Value = serde_json::from_str(&body).unwrap();
    let read = &asked["reads"][0];
    assert_eq!(
        (&read["program"], &read["id"], &read["after"]),
        (&json!("claude_code"), &json!("a1"), &json!("2"))
    );

    let wrong = json!({ "device": DOCKER_HOST, "read": read["read"], "state": "read", "entries": [], "more": false });
    assert_eq!(
        daemon_post(&daemons, "/daemon/v1/sessions/content", &token, &wrong)
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    let content = json!({
        "device": PVE_01,
        "read": read["read"],
        "state": "read",
        "entries": [{ "sequence": 3, "content": { "change": "said", "text": MARKER } }],
        "more": true,
    });
    assert_eq!(
        daemon_post(&daemons, "/daemon/v1/sessions/content", &token, &content)
            .await
            .0,
        StatusCode::NO_CONTENT
    );

    let answer = reading.await.unwrap();
    assert!(answer["errors"].is_null(), "{answer}");
    let given = &answer["data"]["agentSessionContent"];
    assert_eq!(given["state"], "READ");
    assert_eq!(given["more"], true);
    assert_eq!(given["entries"][0]["sequence"], "3");
    assert_eq!(given["entries"][0]["content"]["text"], MARKER);

    assert_eq!(rows_holding(&pool, MARKER).await, Vec::<String>::new());
    let logged = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
    assert!(
        logged.contains("/daemon/v1/sessions/content"),
        "the capture saw the flow"
    );
    assert!(
        !logged.contains(MARKER),
        "a log line holds content of a session"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn k8_13_content_for_no_waiting_read_is_dropped_and_a_second_poll_is_refused(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let stray = json!({
        "device": PVE_01,
        "read": "0192f5c4-6f1e-4a3b-9c2d-5e8f1a2b3c4e",
        "state": "read",
        "entries": [{ "sequence": 1, "content": { "change": "said", "text": MARKER } }],
        "more": false,
    });
    assert_eq!(
        daemon_post(&daemons, "/daemon/v1/sessions/content", &token, &stray)
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    let (status, body) = daemon_post(
        &daemons,
        "/daemon/v1/sessions/content",
        &token,
        &json!({ "device": PVE_01, "read": 7 }),
    )
    .await;
    assert_eq!(
        (status, body.contains(MARKER)),
        (StatusCode::BAD_REQUEST, false)
    );
    assert_eq!(
        daemon_post(
            &daemons,
            "/daemon/v1/sessions/reads",
            "anima_daemon_not-a-token",
            &json!({ "device": PVE_01 })
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );

    let node = daemons.clone();
    let node_token = token.clone();
    let first = tokio::spawn(async move {
        daemon_post(
            &node,
            "/daemon/v1/sessions/reads",
            &node_token,
            &json!({ "device": PVE_01 }),
        )
        .await
    });
    tokio::time::sleep(Duration::from_millis(200)).await;
    let second = daemon_post(
        &daemons,
        "/daemon/v1/sessions/reads",
        &token,
        &json!({ "device": PVE_01 }),
    )
    .await;
    assert_eq!(second.0, StatusCode::SERVICE_UNAVAILABLE);
    first.abort();
    assert_eq!(rows_holding(&pool, MARKER).await, Vec::<String>::new());
}
