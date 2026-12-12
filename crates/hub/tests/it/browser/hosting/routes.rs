use chrono::TimeDelta;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::{PUBLIC, browser_hub, code, enrol, operator_cookie, post, start};

const APPROVE: &str = "mutation($input: HostingRouteApprovalInput!) {
    approveHostingRouteRequest(input: $input) { id state routeId waitsFor }
}";

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h109_fresh_browser_cannot_approve_an_idle_expired_requester(pool: PgPool) {
    let secret = enrol(&pool).await;
    let sign_in = start() + TimeDelta::seconds(30);
    let session = operator_cookie(&pool, &code(&secret, sign_in)).await;
    let now = sign_in + TimeDelta::seconds(30);
    let router = browser_hub(&pool, now);
    let request = seed_idle_request(&pool, now).await;
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];
    let answer = post(
        &router,
        &headers,
        APPROVE,
        json!({
            "input": { "id": request, "revision": 1, "totpCode": code(&secret, now) }
        }),
    )
    .await
    .json();
    assert_eq!(
        answer["errors"][0]["extensions"]["code"], "NOT_FOUND",
        "{answer}"
    );
    let (routes, last_step): (i64, i64) = sqlx::query_as(
        "select (select count(*) from routes.route), totp_last_step from access.operators",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((routes, last_step), (0, sign_in.timestamp() / 30));
}

async fn seed_idle_request(pool: &PgPool, now: chrono::DateTime<chrono::Utc>) -> Uuid {
    let request = Uuid::now_v7();
    let requester = Uuid::now_v7();
    sqlx::query(
        "insert into access.api_tokens
           (id, operator_id, token_hash, kind, scope, expires_at, created_at, idle_seconds, last_used_at)
         select $1, id, $2, 'login', 'write', $3, $4, 3600, $4 from access.operators",
    )
    .bind(requester)
    .bind(vec![17u8; 32])
    .bind(now + TimeDelta::days(1))
    .bind(now - TimeDelta::hours(1))
    .execute(pool)
    .await
    .unwrap();

    let intent = json!({
        "name": "photos.apps.example.net",
        "application": "0190a000-0000-7000-8009-000000000001",
        "device": "0190a000-0000-7000-8002-000000000002",
        "device_name": "atlas", "device_revision": start(), "port": 3000, "same_site": false,
        "observation": { "container_id": "a".repeat(64), "bindings": ["0.0.0.0"], "target_ip": "10.10.0.21" }
    });
    sqlx::query(
        "insert into hosting.route_requests
            (id, operator_id, requester_id, intent, revision, created_at, expires_at)
         select $1, operator_id, id, $3, 1, $4, $5 from access.api_tokens where id = $2",
    )
    .bind(request)
    .bind(requester)
    .bind(intent)
    .bind(now - TimeDelta::minutes(1))
    .bind(now + TimeDelta::minutes(29))
    .execute(pool)
    .await
    .unwrap();
    request
}
