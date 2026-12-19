//! H180: who reads operator logs and who reads granted history, on one Hub with the H92 follow
//! and an H82 grant. Production Hub code, not a model.

use super::*;
use anima_hub::clock::Clock as _;
use crate::daemon::harness::{DOCKER_HOST, api_key};

/// A synthetic managed application, installed on `PVE_01` by a seeded binding row.
const APPLICATION: &str = "0191c000-0000-7000-8000-0000000018a0";
const STATUS: &str =
    "query($request: ID!) { containerFollowStatus(requestId: $request) { state } }";
const LOG: &str = "query($device: ID!, $container: String!) {
    containerLog(deviceId: $device, containerId: $container, lines: 5) { lines { text } } }";
const DETAIL: &str = "query($device: ID!, $container: String!) {
    containerDetail(deviceId: $device, containerId: $container) { restartCount startedAt } }";
const SUMMARY: &str = "query($app: ID!, $device: ID!) {
    chosen: applicationHistorySummary(applicationId: $app, deviceId: $device) { nodes { id } } }";
const AUDIT: &str = "{ audit(first: 50) { edges { node { targetId change } } } }";

/// An agent key with an H82 grant for the exact pair that expires one hour from now.
async fn granted_agent(hub: &Daemons, pool: &PgPool) -> String {
    sqlx::query(
        "INSERT INTO jobs.application_machines
           (application_id, device_id, history_known, history_installed)
         VALUES ($1::uuid, $2::uuid, true, true)",
    )
    .bind(APPLICATION)
    .bind(PVE_01)
    .execute(pool)
    .await
    .unwrap();
    let now = hub.clock.now();
    let input = json!({
        "name": "h180-agent", "scope": "WRITE", "madeFor": "AGENT",
        "expiresAt": now + TimeDelta::days(3), "permissions": ["APPLICATION_HISTORY"],
        "applicationHistory": [{
            "applicationId": APPLICATION, "deviceId": PVE_01, "expiresAt": now + TimeDelta::hours(1),
        }],
    });
    let made = hub
        .operate(
            "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }",
            json!({ "input": input }),
        )
        .await;
    made["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap_or_else(|| panic!("no key: {made}"))
        .to_owned()
}

async fn refused_every_log_root(hub: &Daemons, key: &str, (request, id): (&Value, &Value)) {
    let mut fresh = request.clone();
    fresh["request"] = json!(Uuid::new_v4());
    let target = json!({ "device": DOCKER_HOST, "container": "a".repeat(64) });
    for (document, variables) in [
        (GQL_START, fresh),
        (STATUS, json!({ "request": request["request"] })),
        (GQL_PAGE, json!({ "followId": id })),
        (GQL_STOP, json!({ "id": id })),
        (LOG, target.clone()),
        (DETAIL, target),
    ] {
        let answer = hub.graphql(Some(key), document, variables).await;
        let code = &answer["errors"][0]["extensions"]["code"];
        assert_eq!(code, "FORBIDDEN", "{answer}");
        assert!(!answer.to_string().contains(CANARY));
    }
}

fn follow_change(answer: &Value, id: &Value) -> Value {
    answer["data"]["audit"]["edges"]
        .as_array()
        .unwrap_or_else(|| panic!("no audit: {answer}"))
        .iter()
        .find(|edge| edge["node"]["targetId"] == *id)
        .expect("the audit entry of the follow")["node"]["change"]
        .clone()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h180_a_granted_agent_reads_job_history_until_expiry_and_never_a_log(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let daemon = hub.token_for(PVE_01).await;
    let agent = granted_agent(&hub, &pool).await;
    let reader = api_key(&hub, "READ", hub.clock.now()).await;
    let (request, id) = streaming(&hub, &daemon).await;
    for key in [&agent, &reader] {
        refused_every_log_root(&hub, key, (&request, &id)).await;
    }
    assert!(page(&hub, &id, None).await.to_string().contains(CANARY));

    let operator = follow_change(&hub.operate(AUDIT, json!({})).await, &id);
    assert_eq!(operator["operation"], "container_follow", "{operator}");
    assert_eq!(operator["containerId"], "a".repeat(64));
    let audit = hub.graphql(Some(&agent), AUDIT, json!({})).await;
    assert_eq!(follow_change(&audit, &id), json!({}));
    assert!(!audit.to_string().contains(&"a".repeat(64)));

    let pair = json!({ "app": APPLICATION, "device": PVE_01 });
    let eligible = hub.graphql(Some(&agent), SUMMARY, pair.clone()).await;
    assert_eq!(eligible, json!({ "data": { "chosen": { "nodes": [] } } }));
    hub.clock.advance(TimeDelta::hours(1));
    let expired = hub.graphql(Some(&agent), SUMMARY, pair).await;
    assert_eq!(expired, json!({ "data": { "chosen": null } }));
}

async fn declared(hub: &Daemons, document: &str, variables: Value) -> Value {
    let body = json!({ "query": document, "variables": variables }).to_string();
    let request = Request::post("/graphql")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {}", hub.operator))
        .header("anima-actor", "agent")
        .body(Body::from(body))
        .unwrap();
    let (status, text) = hub.send(request, PERMITTED).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    serde_json::from_str(&text).unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h180_a_declared_agent_on_the_operator_session_gets_no_follow_but_reaches_the_snapshot(
    pool: PgPool,
) {
    let hub = Daemons::served(&pool, start()).await;
    hub.token_for(PVE_01).await;
    let start = || {
        json!({ "device": PVE_01, "container": "a".repeat(64), "request": Uuid::new_v4(), "tail": 0 })
    };
    let follow = declared(&hub, GQL_START, start()).await;
    let code = &follow["errors"][0]["extensions"]["code"];
    assert_eq!(code, "FORBIDDEN", "{follow}");
    // Negative control, not a guard: the snapshot root has no check of the declared actor, so the
    // same request reaches the device, which has no accepted host key in this fixture.
    let target = json!({ "device": DOCKER_HOST, "container": "a".repeat(64) });
    let snapshot = declared(&hub, LOG, target).await;
    let code = &snapshot["errors"][0]["extensions"]["code"];
    assert_eq!(code, "CONFLICT", "{snapshot}");
    let person = hub.operate(GQL_START, start()).await;
    assert!(
        person["data"]["startContainerFollow"]["followId"].is_string(),
        "{person}"
    );
}
