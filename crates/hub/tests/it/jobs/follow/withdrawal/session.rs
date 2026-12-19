//! H180: the loss of the operator session during a stream. Production Hub code, not a model.

use super::*;
use anima_hub::clock::Clock as _;

async fn reason(pool: &PgPool, id: &Value) -> Option<String> {
    sqlx::query_scalar("SELECT reason FROM jobs.container_follows WHERE id::text = $1")
        .bind(id.as_str().unwrap())
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The fixed end reason that the Hub records within `seconds` of real time.
async fn recorded(pool: &PgPool, id: &Value, seconds: u64) -> Option<String> {
    let wait = std::time::Duration::from_secs(seconds);
    let found = tokio::time::timeout(wait, async {
        loop {
            if let Some(reason) = reason(pool, id).await {
                return reason;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
    })
    .await;
    found.ok()
}

/// The page of `token` with the HTTP status, so that a refused credential is visible too.
async fn page_as(hub: &Daemons, token: &str, id: &Value) -> (StatusCode, String) {
    let body = json!({ "query": GQL_PAGE, "variables": { "followId": id } }).to_string();
    let request = Request::post("/graphql")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from(body))
        .unwrap();
    hub.send(request, PERMITTED).await
}

/// A follow that a separate session of the operator started, the worker claimed and the ring
/// holds the canary of: that session and the follow ID.
async fn session_stream(hub: &Daemons, daemon: &str) -> (String, Value) {
    let session = hub.sign_in().await;
    let start = json!({
        "device": PVE_01, "container": "a".repeat(64), "request": Uuid::new_v4(), "tail": 0,
    });
    let started = hub.graphql(Some(&session), GQL_START, start).await;
    let id = started["data"]["startContainerFollow"]["followId"].clone();
    assert!(id.is_string(), "{started}");
    claim(hub, daemon).await;
    let (status, _) = report(hub, daemon, &chunk(&id).to_string()).await;
    assert_eq!(status, StatusCode::OK);
    let (_, body) = page_as(hub, &session, &id).await;
    assert!(body.contains(CANARY));
    (session, id)
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h180_sign_out_during_a_stream_ends_the_follow_at_the_next_chunk(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let daemon = hub.token_for(PVE_01).await;
    let (session, id) = session_stream(&hub, &daemon).await;
    let out = hub
        .graphql(Some(&session), "mutation { logout }", json!({}))
        .await;
    assert_eq!(out["data"]["logout"], true, "{out}");
    let (status, body) = page_as(&hub, &session, &id).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        body.contains("UNAUTHENTICATED") && !body.contains(CANARY),
        "{body}"
    );

    let (_, late) = report(&hub, &daemon, &lines(&id, 3, &[CANARY])).await;
    assert_eq!(late["error"], "NOT_HOLDER", "{late}");
    assert_eq!(reason(&pool, &id).await.as_deref(), Some("expired"));
    let other = hub.operate(GQL_PAGE, json!({ "followId": id })).await;
    assert!(other["data"]["pageContainerFollow"].is_null(), "{other}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h180_a_silent_worker_cannot_keep_the_ring_after_the_session_expires(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let daemon = hub.token_for(PVE_01).await;
    let (session, id) = session_stream(&hub, &daemon).await;
    // The absolute expiry of each login session passes one second from now.
    sqlx::query("UPDATE access.api_tokens SET expires_at = $1 WHERE kind = 'login'")
        .bind(hub.clock.now() + TimeDelta::seconds(1))
        .execute(&pool)
        .await
        .unwrap();
    hub.clock.advance(TimeDelta::seconds(2));
    let (_, body) = page_as(&hub, &session, &id).await;
    assert!(
        body.contains("UNAUTHENTICATED") && !body.contains(CANARY),
        "{body}"
    );
    // The worker sends nothing, and nothing has ended the follow yet.
    assert_eq!(recorded(&pool, &id, 1).await, None);

    // Past the 20-second reader lease of the last accepted page.
    hub.clock.advance(TimeDelta::seconds(19));
    assert_eq!(recorded(&pool, &id, 3).await.as_deref(), Some("expired"));
    let (_, late) = report(&hub, &daemon, &lines(&id, 3, &[CANARY])).await;
    assert_eq!(late["error"], "NOT_HOLDER", "{late}");
}
