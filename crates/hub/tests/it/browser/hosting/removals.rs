mod eligibility;
mod fences;

use axum::Router;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{PUBLIC, TARGET, browser_hub, operator_cookie, post};
use crate::{
    hub::{Hub, PASSWORD, USERNAME, start},
    totp::{code, enrol},
};

const APP: &str = "0190a000-0000-7000-8009-000000000113";
const NAME: &str = "photos.apps.example.net";
const PREPARE: &str = "mutation($input: HostingRouteRemovalInput!) {
    prepareHostingRouteRemoval(input: $input) { id revision state }
}";
const REVIEW: &str = "query($id: ID!) {
    hostingRouteRemovalReview(id: $id) {
        request { id revision state } reviewDigest issue
        target { routeId name applicationId deviceId redirectHost waitsFor localRecords }
    }
}";
const APPROVE: &str = "mutation($input: HostingRouteRemovalApproval!) {
    approveHostingRouteRemoval(input: $input) { id state receipt { routeId removedAt } }
}";
const READ: &str = "query($id: ID!) { applicationRoute(id: $id) { id name } }";

async fn route(pool: &PgPool, name: &str) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "insert into routes.route (id, name, application_id, device_id, kind, access,
            redirect_to, token, created_at)
         values ($1, $2, $3::text::uuid, $4::text::uuid, 'redirect', 'private',
            'https://example.net/private-path?secret=fixture-marker', repeat('a', 64), $5)",
    )
    .bind(id)
    .bind(name)
    .bind(APP)
    .bind(TARGET)
    .bind(start())
    .execute(pool)
    .await
    .unwrap();
    id
}

async fn certificate<'a>(db: impl sqlx::PgExecutor<'a>, id: Uuid) {
    sqlx::query("insert into routes.certificate values ($1, 'synthetic-chain', decode('01', 'hex'), $2, $3, null)")
        .bind(id)
        .bind(start() + TimeDelta::days(3))
        .bind(start())
        .execute(db)
        .await
        .unwrap();
}

async fn prepare(pool: &PgPool, secret: &[u8], route: Uuid) -> (Value, String) {
    let hub = Hub::new(pool, start());
    let answer = hub
        .post(
            None,
            "mutation($input: LoginInput!) { login(input: $input) { token } }",
            json!({ "input": {
                "username": USERNAME, "password": PASSWORD, "totpCode": code(secret, start()),
            }}),
        )
        .await;
    let login = answer["data"]["login"]["token"]
        .as_str()
        .expect("requester login");
    let response = hub
        .post(
            Some(login),
            PREPARE,
            json!({ "input": {
                "routeId": route, "expectedName": NAME, "applicationId": APP, "deviceId": TARGET,
            }}),
        )
        .await;
    let request = &response["data"]["prepareHostingRouteRemoval"];
    assert_eq!(request["state"], "PENDING_REVIEW", "{response}");
    (request["id"].clone(), login.to_owned())
}

async fn review(router: &Router, headers: &[(&str, &str)], id: &Value) -> Value {
    let answer = post(router, headers, REVIEW, json!({ "id": id }))
        .await
        .json();
    assert!(answer.get("errors").is_none(), "{answer}");
    answer["data"]["hostingRouteRemovalReview"].clone()
}

async fn approve(router: &Router, headers: &[(&str, &str)], review: &Value, totp: &str) -> Value {
    post(
        router,
        headers,
        APPROVE,
        json!({ "input": {
            "id": review["request"]["id"], "revision": review["request"]["revision"],
            "reviewDigest": review["reviewDigest"], "totpCode": totp,
        }}),
    )
    .await
    .json()
}

fn refused(answer: &Value, code: &str) {
    assert_eq!(answer["errors"][0]["extensions"]["code"], code, "{answer}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h113_fresh_browser_removes_the_exact_pending_route_and_replays_the_same_receipt(
    pool: PgPool,
) {
    let secret = enrol(&pool).await;
    let chosen = route(&pool, NAME).await;
    let peer = route(&pool, "peer.apps.example.net").await;
    certificate(&pool, peer).await;
    sqlx::query("insert into jobs.application_machines values ($1::text::uuid, $2::text::uuid)")
        .bind(APP)
        .bind(TARGET)
        .execute(&pool)
        .await
        .unwrap();
    let (id, requester) = prepare(&pool, &secret, chosen).await;
    let sign_in_at = start() + TimeDelta::seconds(30);
    let used = code(&secret, sign_in_at);
    let session = operator_cookie(&pool, &used).await;
    let now = sign_in_at + TimeDelta::seconds(30);
    let router = browser_hub(&pool, now);
    let fresh = code(&secret, now);
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];

    let comment = review(&router, &headers, &id).await;
    assert_eq!(comment["target"]["redirectHost"], "example.net");
    assert_eq!(comment["target"]["waitsFor"], "PROOF");
    assert!(!comment.to_string().contains("fixture-marker"));
    assert!(!comment.to_string().contains("private-path"));
    refused(
        &approve(
            &router,
            &[("origin", "https://elsewhere.invalid"), headers[1]],
            &comment,
            &fresh,
        )
        .await,
        "UNAUTHENTICATED",
    );
    refused(
        &approve(&router, &headers, &comment, &used).await,
        "FORBIDDEN",
    );

    let raced = fences::certificate_during_approval(
        &pool,
        chosen,
        approve(&router, &headers, &comment, &fresh),
    )
    .await;
    refused(&raced, "CONFLICT");
    let checked = review(&router, &headers, &id).await;
    assert_ne!(checked["reviewDigest"], comment["reviewDigest"]);
    assert_eq!(
        checked["target"]["localRecords"],
        json!(["CERTIFICATE_AND_KEY", "TRAFFIC_COUNTERS"])
    );

    let (accepted, repeated) = tokio::join!(
        approve(&router, &headers, &checked, &fresh),
        approve(&router, &headers, &checked, &fresh),
    );
    let receipt = &accepted["data"]["approveHostingRouteRemoval"];
    assert_eq!(receipt["state"], "REMOVED", "{accepted}");
    assert_eq!(receipt["receipt"]["routeId"], json!(chosen));
    let removed_at = receipt["receipt"]["removedAt"]
        .as_str()
        .unwrap()
        .parse::<DateTime<Utc>>()
        .unwrap();
    assert_eq!(removed_at, now);
    assert_eq!(accepted, repeated);
    let scoped = Hub::new(&pool, now).post(
        Some(&requester),
        "query($id: ID!) { hostingRouteRemovalRequest(id: $id) { id state receipt { routeId removedAt } } }",
        json!({ "id": id }),
    ).await;
    assert_eq!(scoped["data"]["hostingRouteRemovalRequest"], *receipt);

    refused(
        &approve(&router, &headers, &comment, &fresh).await,
        "CONFLICT",
    );
    let mut other_revision = checked;
    other_revision["request"]["revision"] = json!(2);
    refused(
        &approve(&router, &headers, &other_revision, &fresh).await,
        "CONFLICT",
    );

    let removed = post(&router, &headers, READ, json!({ "id": chosen }))
        .await
        .json();
    assert!(removed["data"]["applicationRoute"].is_null(), "{removed}");
    let retained = post(&router, &headers, READ, json!({ "id": peer }))
        .await
        .json();
    assert_eq!(retained["data"]["applicationRoute"]["id"], json!(peer));

    let rows: (i64, i64, i64, i64, i64) = sqlx::query_as(
        "select (select count(*) from routes.certificate where route_id = $1),
                (select count(*) from routes.traffic where route_id = $1),
                (select count(*) from routes.certificate where route_id = $2),
                (select count(*) from jobs.application_machines),
                (select count(*) from jobs.jobs)",
    )
    .bind(chosen)
    .bind(peer)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(rows, (0, 0, 1, 1, 0));
    let audits: Vec<Value> = sqlx::query_scalar(
        "select change from events.audit_log where change->>'hostingRequestId' = $1",
    )
    .bind(id.as_str().unwrap())
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(audits.len(), 1);
    assert_eq!(audits[0]["routeId"], json!(chosen));
    assert_eq!(audits[0]["redirectHost"], "example.net");
    assert!(audits[0]["redirectTo"].is_null());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h113_direct_deletion_and_same_name_replacement_refuse_the_stale_review(pool: PgPool) {
    let secret = enrol(&pool).await;
    let chosen = route(&pool, NAME).await;
    let (id, _) = prepare(&pool, &secret, chosen).await;
    let sign_in_at = start() + TimeDelta::seconds(30);
    let session = operator_cookie(&pool, &code(&secret, sign_in_at)).await;
    let now: DateTime<Utc> = sign_in_at + TimeDelta::seconds(30);
    let router = browser_hub(&pool, now);
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];
    let checked = review(&router, &headers, &id).await;
    let direct = post(
        &router,
        &headers,
        "mutation($id: ID!) { removeApplicationRoute(id: $id) }",
        json!({ "id": chosen }),
    )
    .await
    .json();
    assert_eq!(direct["data"]["removeApplicationRoute"], json!(chosen));
    let replacement = route(&pool, NAME).await;
    refused(
        &approve(&router, &headers, &checked, &code(&secret, now)).await,
        "CONFLICT",
    );
    let next = review(&router, &headers, &id).await;
    assert_eq!(next["issue"], "TARGET_CHANGED_OR_MISSING");
    assert!(next["target"].is_null());
    assert!(next["reviewDigest"].is_null());
    let peer = post(&router, &headers, READ, json!({ "id": replacement }))
        .await
        .json();
    assert_eq!(peer["data"]["applicationRoute"]["id"], json!(replacement));
}
