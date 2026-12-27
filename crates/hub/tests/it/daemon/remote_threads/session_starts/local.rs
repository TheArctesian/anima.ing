//! The imported reference and the claim must agree on one local route.
use super::*;

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn ch23_local_session_keeps_its_model_through_import_and_claim(pool: PgPool) {
    local_session(pool, "@ollama/demo:7b").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn ch24_custom_session_keeps_its_port_through_import_and_claim(pool: PgPool) {
    local_session(pool, "@local/8080/org/demo:7b").await;
}

async fn local_session(pool: PgPool, model: &str) {
    let (daemons, token) = ready(&pool, "on").await;
    let now = pushing_now(&pool).await;
    let mut batch = cpu_batch(PVE_01, now, 5.0);
    batch["sessionReferences"] = json!({ "revision": 1, "sessions": [{
        "program": "codex", "id": "s-019a", "repository": "github.com/acme/app",
        "localModel": model, "title": "A title", "startedAt": time(now), "activityAt": time(now) }] });
    assert_eq!(daemons.push(&token, &batch).await.0, StatusCode::OK);
    let listed = daemons
        .operate(
            "{ agentSessionReferences { nodes { id localModel } } }",
            json!({}),
        )
        .await;
    let row = &listed["data"]["agentSessionReferences"]["nodes"][0];
    assert_eq!(row["localModel"], model);
    let reference = &row["id"];
    daemons
        .operate(
            "mutation($id: ID!) { importAgentSession(reference: $id) { id } }",
            json!({ "id": reference }),
        )
        .await;

    resume(&daemons, reference, model).await;
    let (status, work) = post(&daemons, &token, "/work/v1/claim", claim("on")).await;
    assert_eq!(status, StatusCode::OK, "{work}");
    assert_eq!(work["parameters"]["session"], "s-019a");
    assert_eq!(work["parameters"]["local_model"], model);
    assert_eq!(work["parameters"]["access"], "ask");
    assert!(work["parameters"].get("unattended").is_none());
}

async fn resume(daemons: &Daemons, reference: &Value, model: &str) {
    let launch = "00000000-0000-4000-8000-000000000d05";
    let mut extra = json!({"continues": reference});
    let missing = daemons.operate(START, start(launch, &extra)).await;
    assert_eq!(code(&missing), "VALIDATION", "{missing}");
    extra["access"] = json!("local_ask");
    extra["localModel"] = json!("@lmstudio/demo:7b");
    let wrong = daemons.operate(START, start(launch, &extra)).await;
    assert_eq!(code(&wrong), "VALIDATION", "{wrong}");
    extra["localModel"] = json!(model);
    let unattended = as_agent(daemons, START, start(launch, &extra)).await;
    assert_eq!(code(&unattended), "FORBIDDEN", "{unattended}");
    let continued = daemons.operate(START, start(launch, &extra)).await;
    assert_eq!(
        continued["data"]["startAgentSession"]["state"], "queued",
        "{continued}"
    );
}
