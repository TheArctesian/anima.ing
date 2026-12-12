use chrono::TimeDelta;
use sqlx::PgPool;

use super::{
    NAME, PUBLIC, approve, browser_hub, code, enrol, operator_cookie, prepare, refused, review,
    route, start,
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h113_expired_requester_and_revoked_reviewer_leave_the_route(pool: PgPool) {
    let secret = enrol(&pool).await;
    let chosen = route(&pool, NAME).await;
    let (id, _) = prepare(&pool, &secret, chosen).await;
    let sign_in_at = start() + TimeDelta::seconds(30);
    let session = operator_cookie(&pool, &code(&secret, sign_in_at)).await;
    let now = sign_in_at + TimeDelta::seconds(30);
    let router = browser_hub(&pool, now);
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];
    let checked = review(&router, &headers, &id).await;
    sqlx::query(
        "update access.api_tokens set idle_seconds = 20, last_used_at = $2
         where id = (select requester_id from hosting.route_removal_requests where id = $1::text::uuid)",
    )
    .bind(id.as_str().unwrap())
    .bind(start())
    .execute(&pool)
    .await
    .unwrap();
    let fresh = code(&secret, now);
    refused(
        &approve(&router, &headers, &checked, &fresh).await,
        "NOT_FOUND",
    );
    sqlx::query("delete from access.api_tokens where kind = 'browser'")
        .execute(&pool)
        .await
        .unwrap();
    refused(
        &approve(&router, &headers, &checked, &fresh).await,
        "UNAUTHENTICATED",
    );
    let remaining: bool =
        sqlx::query_scalar("select exists(select 1 from routes.route where id = $1)")
            .bind(chosen)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(remaining);
}
