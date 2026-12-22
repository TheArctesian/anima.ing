mod removals;
mod route_check;
mod routes;

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use anima_hub::clock::Clock;
use axum::Router;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

mod recovery;

use super::{PUBLIC, SIGN_IN, browser_hub, browser_hub_with_schema_clock, cookie, post};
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
    let recorded: Vec<String> = sqlx::query_scalar(
        "select entry_id from catalogue.installs where application_id = $1::text::uuid",
    )
    .bind(receipt["applicationId"].as_str())
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(recorded.len(), 1, "the hub records the install (task H317)");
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
    assert_unused_factor(&pool, sign_in_at).await;
}

async fn idle_requester(
    pool: &PgPool,
    request: &Value,
    last_used: Option<DateTime<Utc>>,
    seconds: i32,
) {
    let id: uuid::Uuid = request["id"].as_str().unwrap().parse().unwrap();
    let changed = sqlx::query(
        "update access.api_tokens set idle_seconds = $2, last_used_at = $3
         where kind = 'login' and id = (select requester_id from hosting.requests where id = $1)",
    )
    .bind(id)
    .bind(seconds)
    .bind(last_used)
    .execute(pool)
    .await
    .unwrap();
    assert_eq!(changed.rows_affected(), 1);
}

async fn assert_unused_factor(pool: &PgPool, sign_in_at: DateTime<Utc>) {
    let (jobs, used): (i64, i64) = sqlx::query_as(
        "select (select count(*) from jobs.jobs), totp_last_step from access.operators",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!((jobs, used), (0, sign_in_at.timestamp() / 30));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h65_idle_expired_login_cannot_be_approved_by_a_fresh_browser(pool: PgPool) {
    let secret = enrol(&pool).await;
    let request = prepare(&pool, &secret).await;
    let sign_in_at = start() + TimeDelta::seconds(30);
    let session = operator_cookie(&pool, &code(&secret, sign_in_at)).await;
    let now = start() + TimeDelta::seconds(60);
    let router = browser_hub(&pool, now);
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];
    let fresh = code(&secret, now);

    // Ordinary authentication treats an idle limit as expired at equality,
    // and a session with an idle limit and no recorded use as expired.
    for last_used in [Some(start()), None] {
        idle_requester(&pool, &request, last_used, 60).await;
        let refused = approval(&router, &headers, &request, &fresh).await;
        assert_eq!(
            refused["errors"][0]["extensions"]["code"], "NOT_FOUND",
            "{refused}"
        );
        assert_unused_factor(&pool, sign_in_at).await;
    }
}

struct SubmissionClock {
    reads: AtomicUsize,
    before: DateTime<Utc>,
    deadline: DateTime<Utc>,
}

impl Clock for SubmissionClock {
    fn now(&self) -> DateTime<Utc> {
        // Query admission, the root guard and approval's initial check use
        // the start time. The next sample is the final submission deadline.
        if self.reads.fetch_add(1, Ordering::Relaxed) < 3 {
            self.before
        } else {
            self.deadline
        }
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h65_idle_deadline_during_browser_submission_rolls_back_job_and_factor(pool: PgPool) {
    let secret = enrol(&pool).await;
    let request = prepare(&pool, &secret).await;
    idle_requester(&pool, &request, Some(start()), 61).await;
    let sign_in_at = start() + TimeDelta::seconds(30);
    let session = operator_cookie(&pool, &code(&secret, sign_in_at)).await;
    let before = start() + TimeDelta::seconds(60);
    let router = browser_hub_with_schema_clock(
        &pool,
        before,
        Arc::new(SubmissionClock {
            reads: AtomicUsize::new(0),
            before,
            deadline: before + TimeDelta::seconds(1),
        }),
    );
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];
    let refused = approval(&router, &headers, &request, &code(&secret, before)).await;
    assert_eq!(
        refused["errors"][0]["extensions"]["code"], "CONFLICT",
        "{refused}"
    );
    assert_eq!(
        refused["errors"][0]["message"],
        "The approval expired during the submission."
    );
    assert_unused_factor(&pool, sign_in_at).await;
}
