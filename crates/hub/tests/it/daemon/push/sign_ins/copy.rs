//! The copy itself (K8 Sections 14.3 to 14.5): it passes through the hub sealed, is single use,
//! never reaches a table, a log line or an error in plain form, and a node that is down or
//! declines gives the fixed sentence of R-770.

use std::{
    io,
    sync::{Arc, Mutex},
    time::Duration,
};

use anima_hub::fleet::events::process_log;
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use serde_json::json;
use sqlx::PgPool;

use super::{
    SECRET, asked, base64, code, copied_with, copy_body, held, login_file, message, request_of,
    send_copy,
};
use crate::daemon::harness::{DOCKER_HOST, Daemons, PERMITTED, PVE_01, pushing_now};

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

/// Every table, as text, that holds `needle`.
async fn rows_holding(pool: &PgPool, needle: &str) -> Vec<String> {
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

async fn copy_row(pool: &PgPool) -> Option<(String, i64)> {
    sqlx::query_as(
        "SELECT account.device_id::text, value.copy FROM bots.agent_accounts AS account \
         JOIN bots.agent_account_values AS value ON value.account_id = account.id \
         WHERE account.program = 'codex'",
    )
    .fetch_optional(pool)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th205_a_copy_passes_through_sealed_and_no_table_or_log_line_holds_it(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    tracing::callsite::rebuild_interest_cache();

    let daemons = Daemons::served(&pool, pushing_now(&pool).await).await;
    let token = daemons.token_for(PVE_01).await;
    let poll = held(&daemons, &token, PVE_01);
    tokio::time::sleep(Duration::from_millis(200)).await;
    let mutation = asked(&daemons, &daemons.operator, "codex", PVE_01);
    let request = request_of(poll).await;
    assert_eq!(request["program"], "codex");
    let id = request["request"].as_str().unwrap().to_owned();
    let file = login_file();

    let foreign = copy_body(DOCKER_HOST, &request, "sent", Some(&file));
    let refused = send_copy(&daemons, &token, &foreign).await;
    assert_eq!(refused.0, StatusCode::FORBIDDEN, "{}", refused.1);
    let mut other_program = copy_body(PVE_01, &request, "sent", Some(&file));
    other_program["program"] = json!("claude_code");
    let dropped = send_copy(&daemons, &token, &other_program).await;
    assert_eq!(dropped.0, StatusCode::NO_CONTENT, "it tells nothing");

    let body = copy_body(PVE_01, &request, "sent", Some(&file));
    assert_eq!(
        send_copy(&daemons, &token, &body).await.0,
        StatusCode::NO_CONTENT
    );
    let answer = mutation.await.unwrap();
    assert!(answer["errors"].is_null(), "{answer}");
    let kept = &answer["data"]["copyAgentSignInToHub"];
    assert_eq!(
        (&kept["program"], &kept["deviceId"]),
        (&json!("codex"), &json!(PVE_01))
    );
    let first = copy_row(&pool).await.unwrap();

    // The request is single use: a second copy that names it keeps nothing.
    let again = send_copy(&daemons, &token, &body).await;
    assert_eq!(again.0, StatusCode::NO_CONTENT);
    assert_eq!(copy_row(&pool).await.unwrap(), first);

    for needle in [SECRET, base64(&file).as_str(), id.as_str()] {
        assert_eq!(
            rows_holding(&pool, needle).await,
            Vec::<String>::new(),
            "{needle}"
        );
    }
    let action: String = sqlx::query_scalar(
        "SELECT change->>'action' FROM events.audit_log WHERE change->>'action' LIKE 'agent.%'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(action, "agent.account.add");
    let logged = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
    assert!(
        logged.contains("/daemon/v1/sign-ins/copy"),
        "the capture saw the flow"
    );
    for needle in [SECRET, base64(&file).as_str(), id.as_str()] {
        assert!(!logged.contains(needle), "a log line holds {needle}");
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th218_each_copy_takes_a_new_revision_of_the_one_sequence(pool: PgPool) {
    let daemons = Daemons::served(&pool, pushing_now(&pool).await).await;
    let token = daemons.token_for(PVE_01).await;
    let first = copied_with(&daemons, &token, "codex", "sent").await;
    assert!(first["errors"].is_null(), "{first}");
    let (_, one) = copy_row(&pool).await.unwrap();
    let second = copied_with(&daemons, &token, "codex", "sent").await;
    assert!(second["errors"].is_null(), "{second}");
    let (device, two) = copy_row(&pool).await.unwrap();
    assert_eq!(device, PVE_01);
    assert!(two > one, "{one} then {two}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th205_a_node_that_is_down_or_declines_gives_its_sentence_and_no_copy(pool: PgPool) {
    let daemons = Daemons::served(&pool, pushing_now(&pool).await).await;
    let token = daemons.token_for(PVE_01).await;

    let down = asked(&daemons, &daemons.operator, "codex", PVE_01)
        .await
        .unwrap();
    assert_eq!(code(&down), "UNAVAILABLE", "{down}");
    assert!(message(&down).contains("pve-01 is down"), "{down}");
    assert!(
        message(&down).contains("anima-daemon sign-ins allow codex"),
        "{down}"
    );

    for (state, words) in [
        ("off", "pve-01 does not permit a copy of Codex"),
        ("missing", "Codex is not signed in on pve-01"),
        ("refused", "an owner, a mode or a link"),
        ("too_large", "is not a sign-in that Anima can copy"),
        ("unreadable", "is not a sign-in that Anima can copy"),
        ("unsupported", "runs as a system service"),
    ] {
        let answer = copied_with(&daemons, &token, "codex", state).await;
        assert_eq!(code(&answer), "VALIDATION", "{state}: {answer}");
        let field = &answer["errors"][0]["extensions"]["fields"][0];
        assert_eq!(field["field"], "device", "{answer}");
        assert!(
            field["message"].as_str().unwrap().contains(words),
            "{answer}"
        );
    }
    assert_eq!(copy_row(&pool).await, None);

    let unknown = asked(
        &daemons,
        &daemons.operator,
        "codex",
        "0192f5c4-6f1e-4a3b-9c2d-5e8f1a2b3c4e",
    )
    .await
    .unwrap();
    assert_eq!(code(&unknown), "NOT_FOUND", "{unknown}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th205_a_broken_copy_is_malformed_and_ends_the_request(pool: PgPool) {
    let daemons = Daemons::served(&pool, pushing_now(&pool).await).await;
    let token = daemons.token_for(PVE_01).await;
    let poll = held(&daemons, &token, PVE_01);
    tokio::time::sleep(Duration::from_millis(200)).await;
    let mutation = asked(&daemons, &daemons.operator, "codex", PVE_01);
    let request = request_of(poll).await;

    let not_an_object = copy_body(
        PVE_01,
        &request,
        "sent",
        Some(b"[\"SECRET-refresh-token-9c4d\"]"),
    );
    let (status, body) = send_copy(&daemons, &token, &not_an_object).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(!body.contains(SECRET), "a refusal never echoes the body");
    let answer = mutation.await.unwrap();
    assert_eq!(code(&answer), "UNAVAILABLE", "{answer}");
    assert!(!answer.to_string().contains(SECRET));
    assert_eq!(copy_row(&pool).await, None);

    // A broken body is MALFORMED also when it names no request, so the answer tells nothing.
    let file = login_file();
    let mut stray = copy_body(PVE_01, &request, "off", Some(&file));
    stray["request"] = json!("0192f5c4-6f1e-4a3b-9c2d-5e8f1a2b3c4e");
    assert_eq!(
        send_copy(&daemons, &token, &stray).await.0,
        StatusCode::BAD_REQUEST
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th205_one_long_request_for_each_node_and_a_foreign_device_is_refused(pool: PgPool) {
    let daemons = Daemons::served(&pool, pushing_now(&pool).await).await;
    let token = daemons.token_for(PVE_01).await;
    let first = held(&daemons, &token, PVE_01);
    tokio::time::sleep(Duration::from_millis(200)).await;
    let second = held(&daemons, &token, PVE_01).await.unwrap();
    assert_eq!(second.0, StatusCode::SERVICE_UNAVAILABLE, "{}", second.1);
    let foreign = held(&daemons, &token, DOCKER_HOST).await.unwrap();
    assert_eq!(foreign.0, StatusCode::FORBIDDEN, "{}", foreign.1);
    let stranger = held(&daemons, "anima_daemon_not-a-token", PVE_01)
        .await
        .unwrap();
    assert_eq!(stranger.0, StatusCode::UNAUTHORIZED);
    first.abort();
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th205_the_empty_answer_is_never_stored_by_a_cache(pool: PgPool) {
    let daemons = Daemons::served(&pool, pushing_now(&pool).await).await;
    let token = daemons.token_for(PVE_01).await;
    let unasked = json!({ "request": "00000000-0000-4000-8000-000000000001", "program": "codex" });
    let file = login_file();
    let body = copy_body(PVE_01, &unasked, "sent", Some(&file));
    let request = Request::post("/daemon/v1/sign-ins/copy")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from(body.to_string()))
        .unwrap();

    let answer = daemons.answer(request, PERMITTED).await;

    assert_eq!(answer.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        answer.headers().get(header::CACHE_CONTROL).unwrap(),
        "no-store"
    );
}
