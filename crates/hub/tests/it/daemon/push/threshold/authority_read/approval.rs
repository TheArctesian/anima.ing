//! An inert scoped request and an independent Browser approval commute with replay.

use std::net::SocketAddr;

use anima_hub::{
    fleet::{access::PublicOrigin, events::Bus},
    router_at,
    schema::build_schema,
};
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt as _;
use uuid::Uuid;

use super::{Daemons, PVE_01, bind_profile, configured, create, error, pushing_now};

mod races;
mod timing;
use crate::hub::{PASSWORD, USERNAME, dependencies};

const ORIGIN: &str = "https://threshold-fixture.invalid";
const PREPARE: &str = "mutation($input: DeviceThresholdProposalInput!) {
    prepareDeviceThresholdChange(input: $input) { id deviceId revision state expiresAt }
}";
const REVIEW: &str = "query($id: ID!) {
    deviceThresholdReview(requestId: $id) { request { state } approvalIntent proposedThresholdBasisPoints destinationIds }
}";
const APPROVE: &str = "mutation($id: ID!, $revision: ID!, $intent: String!) {
    approveDeviceThresholdChange(requestId: $id, expectedRevision: $revision, approvalIntent: $intent) {
        id deviceId revision state expiresAt ruleId ruleRevision
    }
}";
const RECEIPT: &str = "query($id: ID!) {
    deviceThresholdChange(requestId: $id) { id deviceId revision state expiresAt ruleId ruleRevision }
}";

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_prepare_is_inert_and_one_browser_intent_commits_one_exact_change(
    pool: PgPool,
) {
    let now = pushing_now(&pool).await;
    let hub = Daemons::at(&pool, now).await;
    hub.token_for(PVE_01).await;
    let generation = configured(&pool, now).await;
    bind_profile(&pool, generation).await;
    let key = create(&hub, true, true).await;
    let agent = key["data"]["createApiKey"]["secret"].as_str().unwrap();
    let web = browser(&pool, &hub);
    let proposal = prepare_input(Uuid::new_v4(), 7_500);
    let draft = agent_post(&web, agent, PREPARE, proposal.clone()).await;
    assert_eq!(
        draft,
        agent_post(&web, agent, PREPARE, proposal).await,
        "{draft}"
    );
    let request = &draft["data"]["prepareDeviceThresholdChange"];
    assert_eq!(request["state"], "PENDING", "{draft}");
    let counts = counts(&pool).await;
    assert_eq!(counts, (1, 0, 0));

    let first = sign_in(&web).await;
    let second = sign_in(&web).await;
    assert_ne!(first, second);
    let id = &request["id"];
    let review = post(&web, REVIEW, json!({ "id": id }), Some(&first), ORIGIN)
        .await
        .1;
    let exact = &review["data"]["deviceThresholdReview"];
    assert_eq!(exact["proposedThresholdBasisPoints"], 7_500, "{review}");
    let intent = exact["approvalIntent"].as_str().unwrap();
    let payload = json!({ "id": id, "revision": request["revision"], "intent": intent });

    let agent_write = hub.graphql(Some(agent), APPROVE, payload.clone()).await;
    assert_eq!(error(&agent_write).1, "FORBIDDEN");
    let cross_session = post(&web, APPROVE, payload.clone(), Some(&second), ORIGIN)
        .await
        .1;
    assert_eq!(error(&cross_session).1, "CONFLICT");
    let wrong_origin = post(
        &web,
        APPROVE,
        payload.clone(),
        Some(&first),
        "https://elsewhere.invalid",
    )
    .await
    .1;
    assert_eq!(error(&wrong_origin).1, "UNAUTHENTICATED");
    assert_eq!(self::counts(&pool).await, counts);

    let (left, right) = tokio::join!(
        post(&web, APPROVE, payload.clone(), Some(&first), ORIGIN),
        post(&web, APPROVE, payload.clone(), Some(&first), ORIGIN)
    );
    assert_eq!(left.1, right.1);
    let approved = &left.1["data"]["approveDeviceThresholdChange"];
    assert_eq!(approved["state"], "APPROVED", "{}", left.1);
    assert_eq!(self::counts(&pool).await, (1, 1, 0));
    let restarted = browser(&pool, &hub);
    let recovered = post(&restarted, APPROVE, payload.clone(), Some(&first), ORIGIN)
        .await
        .1;
    assert_eq!(&recovered["data"]["approveDeviceThresholdChange"], approved);
    let receipt = agent_post(&restarted, agent, RECEIPT, json!({ "id": id })).await;
    assert_eq!(&receipt["data"]["deviceThresholdChange"], approved);
    races::refuse_expired_consumed_replay(&pool, &hub, &web, &first, payload).await;
}

fn prepare_input(request: Uuid, threshold: i32) -> Value {
    json!({ "input": { "requestId": request, "deviceId": PVE_01,
        "change": { "create": { "metric": "CPU", "thresholdBasisPoints": threshold, "destinationIds": [] } }
    } })
}

async fn counts(pool: &PgPool) -> (i64, i64, i64) {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM checks.threshold_fixture_requests),
                (SELECT count(*) FROM checks.threshold_rules),
                (SELECT count(*) FROM notifications.threshold_fixture_intents)",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

fn browser(pool: &PgPool, hub: &Daemons) -> Router {
    browser_with_hosting(pool, hub, false)
}

fn browser_with_hosting(pool: &PgPool, hub: &Daemons, hosted: bool) -> Router {
    let clock = hub.clock.clone();
    let mut parts = dependencies(pool, clock.clone(), Bus::new(16));
    let config = std::sync::Arc::make_mut(&mut parts.config);
    config.public_origin = ORIGIN.to_owned();
    if hosted {
        config.hosted_cloud_key_file = Some("disposable-fixture-uses-no-key-file".into());
    }
    router_at(
        build_schema(parts),
        pool.clone(),
        clock,
        PublicOrigin::new(ORIGIN.to_owned()),
    )
}

async fn sign_in(web: &Router) -> String {
    post(
        web,
        "mutation($input: LoginInput!) { signInBrowser(input: $input) { expiresAt } }",
        json!({ "input": { "username": USERNAME, "password": PASSWORD } }),
        None,
        ORIGIN,
    )
    .await
    .0
    .unwrap()
}

async fn post(
    web: &Router,
    query: &str,
    variables: Value,
    cookie: Option<&str>,
    origin: &str,
) -> (Option<String>, Value) {
    let headers = cookie.map(|cookie| (header::COOKIE, cookie));
    post_with(web, query, variables, (headers, Some(origin))).await
}

async fn agent_post(web: &Router, key: &str, query: &str, variables: Value) -> Value {
    let authorization = format!("Bearer {key}");
    post_with(
        web,
        query,
        variables,
        (Some((header::AUTHORIZATION, &authorization)), None),
    )
    .await
    .1
}

async fn post_with(
    web: &Router,
    query: &str,
    variables: Value,
    (credential, origin): (Option<(header::HeaderName, &str)>, Option<&str>),
) -> (Option<String>, Value) {
    let mut request = Request::post("/graphql").header(header::CONTENT_TYPE, "application/json");
    if let Some(origin) = origin {
        request = request.header(header::ORIGIN, origin);
    }
    if let Some((name, value)) = credential {
        request = request.header(name, value);
    }
    let mut request = request
        .body(Body::from(
            json!({ "query": query, "variables": variables }).to_string(),
        ))
        .unwrap();
    let peer: SocketAddr = format!("{}:50000", crate::hub::CLIENT).parse().unwrap();
    request
        .extensions_mut()
        .insert(axum::extract::ConnectInfo(peer));
    let response = web.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(str::to_owned);
    let response = response.into_body().collect().await.unwrap().to_bytes();
    (cookie, serde_json::from_slice(&response).unwrap())
}
