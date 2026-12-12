use axum::Router;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

mod recovery;

use super::{PUBLIC, SIGN_IN, browser_hub, cookie, post};
use crate::{
    hub::{Hub, PASSWORD, USERNAME, start},
    totp::{code, enrol},
};

const TARGET: &str = "0190a000-0000-7000-8002-000000000002";
const APPROVE: &str = "mutation($input: HostingApprovalInput!) {
    approveHostingRequest(input: $input) { id state jobId applicationId jobState }
}";

async fn prepare(pool: &PgPool, secret: &[u8]) -> Value {
    let hub = Hub::new(pool, start());
    let login = signed_in(&hub, &code(secret, start())).await;
    prepare_using(&hub, &login).await
}

async fn signed_in(hub: &Hub, totp: &str) -> String {
    let signed_in = hub
        .post(
            None,
            "mutation($input: LoginInput!) { login(input: $input) { token } }",
            json!({ "input": {
                "username": USERNAME, "password": PASSWORD, "totpCode": totp
            }}),
        )
        .await;
    signed_in["data"]["login"]["token"]
        .as_str()
        .expect("requester login")
        .to_owned()
}

async fn prepare_using(hub: &Hub, login: &str) -> Value {
    let entry = hub
        .post(
            Some(login),
            "{ catalogueEntry(id: \"vaultwarden\") { hostingRevision } }",
            json!({}),
        )
        .await;
    let made = hub
        .post(
            Some(login),
            "mutation($input: HostingRequestInput!) {
            prepareHostingRequest(input: $input) { id revision recipeRevision }
        }",
            json!({ "input": { "catalogueInstall": {
                "entryId": "vaultwarden", "deviceId": TARGET,
                "recipeRevision": entry["data"]["catalogueEntry"]["hostingRevision"],
            }}}),
        )
        .await;
    assert!(
        made["data"]["prepareHostingRequest"]["id"].is_string(),
        "{made}"
    );
    made["data"]["prepareHostingRequest"].clone()
}

async fn operator_cookie(pool: &PgPool, code: &str) -> String {
    let router = browser_hub(pool, start() + TimeDelta::seconds(30));
    let answer = post(
        &router,
        &[("origin", PUBLIC)],
        SIGN_IN,
        json!({ "input": {
            "username": USERNAME, "password": PASSWORD, "totpCode": code
        }}),
    )
    .await;
    cookie(&answer.token())
}

async fn approval(router: &Router, headers: &[(&str, &str)], row: &Value, code: &str) -> Value {
    post(
        router,
        headers,
        APPROVE,
        json!({ "input": {
            "id": row["id"], "revision": row["revision"],
            "recipeRevision": row["recipeRevision"], "totpCode": code,
        }}),
    )
    .await
    .json()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h65_separate_fresh_browser_review_queues_one_job_under_replay(pool: PgPool) {
    let secret = enrol(&pool).await;
    let request = prepare(&pool, &secret).await;
    let used = code(&secret, start() + TimeDelta::seconds(30));
    let session = operator_cookie(&pool, &used).await;
    let now = start() + TimeDelta::seconds(60);
    let router = browser_hub(&pool, now);
    let fresh = code(&secret, now);
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];
    let foreign = approval(
        &router,
        &[("origin", "https://elsewhere.invalid"), headers[1]],
        &request,
        &fresh,
    )
    .await;
    assert_eq!(
        foreign["errors"][0]["extensions"]["code"],
        "UNAUTHENTICATED"
    );
    let reused = approval(&router, &headers, &request, &used).await;
    assert_eq!(reused["errors"][0]["extensions"]["code"], "FORBIDDEN");

    let mut changed = request.clone();
    changed["revision"] = json!(2);
    let changed = approval(&router, &headers, &changed, &fresh).await;
    assert_eq!(changed["errors"][0]["extensions"]["code"], "CONFLICT");
    let (left, right) = tokio::join!(
        approval(&router, &headers, &request, &fresh),
        approval(&router, &headers, &request, &fresh),
    );
    let receipt = &left["data"]["approveHostingRequest"];
    assert_eq!(receipt["state"], "QUEUED", "{left}");
    assert_eq!(receipt["jobState"], "QUEUED");
    assert_eq!(left, right);
    let count: i64 = sqlx::query_scalar("select count(*) from jobs.jobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 1);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h65_changed_machine_refuses_without_using_the_code_or_queuing(pool: PgPool) {
    let secret = enrol(&pool).await;
    let request = prepare(&pool, &secret).await;
    let sign_in_at = start() + TimeDelta::seconds(30);
    let session = operator_cookie(&pool, &code(&secret, sign_in_at)).await;
    let now = sign_in_at + TimeDelta::seconds(30);
    let router = browser_hub(&pool, now);
    let fresh = code(&secret, now);
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];
    sqlx::query("update devices.devices set updated_at = $1 where id = $2")
        .bind(now)
        .bind(TARGET.parse::<uuid::Uuid>().unwrap())
        .execute(&pool)
        .await
        .unwrap();
    let outcome = approval(&router, &headers, &request, &fresh).await;
    assert_eq!(outcome["errors"][0]["extensions"]["code"], "CONFLICT");
    let (jobs, used): (i64, i64) = sqlx::query_as(
        "select (select count(*) from jobs.jobs), totp_last_step from access.operators",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((jobs, used), (0, sign_in_at.timestamp() / 30));
}
