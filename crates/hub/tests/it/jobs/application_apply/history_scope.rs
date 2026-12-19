//! H82 makes an exact installation lifetime the limit of a key's new history read.
mod back;
mod expiry;

use anima_hub::fleet::events::Actor;
use chrono::TimeDelta;
use serde_json::Value;

use super::{
    APPLICATION, PVE_01, PgPool, StatusCode, Work, enqueue, final_report, hosting, json, preparing,
    report_of,
};

const CREATE: &str = "mutation($input: ApiKeyInput!) { createApiKey(input: $input) {
    secret key { id applicationHistory { applicationId deviceId expiresAt } } } }";
const SUMMARY: &str = "query($app: ID!, $device: ID!, $after: String) {
    chosen: applicationHistorySummary(applicationId: $app, deviceId: $device, first: 1, after: $after) {
        nodes { id kind state reason queuedAt endedAt } pageInfo { endCursor hasNextPage }
    } }";

async fn key(work: &Work, name: &str, scoped: bool) -> Value {
    let mut input = json!({
        "name": name, "scope": "WRITE", "madeFor": "AGENT",
        "expiresAt": work.now() + TimeDelta::days(3)
    });
    if scoped {
        input["permissions"] = json!(["APPLICATION_HISTORY"]);
        input["applicationHistory"] = json!([{
            "applicationId":APPLICATION, "deviceId":PVE_01,
            "expiresAt":work.now() + TimeDelta::days(1)
        }]);
    }
    work.daemons.operate(CREATE, json!({"input":input})).await
}

fn bearer(result: &Value) -> &str {
    result["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap_or_else(|| panic!("key issuance failed: {result}"))
}

async fn summary(work: &Work, token: &str, (device, after): (&str, Value)) -> Value {
    work.daemons
        .graphql(
            Some(token),
            SUMMARY,
            json!({"app":APPLICATION, "device":device, "after":after}),
        )
        .await
}

fn code(result: &Value) -> &Value {
    &result["errors"][0]["extensions"]["code"]
}

async fn verify_audit_scope(work: &Work, token: &str, scopes: &Value) {
    const AUDIT: &str = "{ audit(first: 30) { edges { node { targetType change } } } }";
    let operator = work.daemons.operate(AUDIT, json!({})).await;
    let entry = |result: Value| {
        result["data"]["audit"]["edges"]
            .as_array()
            .unwrap_or_else(|| panic!("audit failed: {result}"))
            .iter()
            .find(|edge| {
                edge["node"]["targetType"] == "api_key"
                    && edge["node"]["change"]["name"] == "own-scope"
            })
            .expect("key creation audit")
            .clone()
    };
    let operator = entry(operator);
    let audited = &operator["node"]["change"]["applicationHistory"][0];
    assert_eq!(audited["applicationId"], scopes[0]["applicationId"]);
    assert_eq!(audited["deviceId"], scopes[0]["deviceId"]);
    let expiry = |scope: &Value| {
        chrono::DateTime::parse_from_rfc3339(scope["expiresAt"].as_str().unwrap()).unwrap()
    };
    assert_eq!(expiry(audited), expiry(&scopes[0]));
    let agent = work.daemons.graphql(Some(token), AUDIT, json!({})).await;
    let agent = entry(agent);
    assert!(agent["node"]["change"].get("applicationHistory").is_none());
}

async fn finish(work: &Work, daemon: &str, (kind, state): (&str, &str)) {
    let mut supported = hosting(PVE_01, &json!([]));
    supported["types"] = json!([kind]);
    let (status, item) = work.claim(daemon, &supported).await;
    assert_eq!(status, StatusCode::OK, "{item}");
    assert_eq!(item["type"], kind);
    preparing(work, daemon, &item).await;
    if state == "done" {
        for phase in ["running", "finishing"] {
            assert_eq!(
                work.report(daemon, &report_of(&item, phase)).await.0,
                StatusCode::OK
            );
        }
    }
    let mut result = final_report(&item, state);
    if kind == "application_apply" && state == "done" {
        result["result"]["health"] = json!("healthy");
    }
    if state == "failed" {
        result["result"]["cause"] = json!("limit_disk");
    }
    assert_eq!(work.report(daemon, &result).await.0, StatusCode::OK);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h82_scoped_history_paginates_one_generation_and_never_follows_reinstall(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let install = enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    assert_eq!(
        code(&key(&work, "before-install", true).await),
        "VALIDATION"
    );
    finish(&work, &daemon, ("application_apply", "done")).await;
    let issued = key(&work, "own-scope", true).await;
    let found = &issued["data"]["createApiKey"]["key"]["applicationHistory"];
    assert_eq!(found[0]["applicationId"], APPLICATION);
    assert_eq!(found[0]["deviceId"], PVE_01);
    let token = bearer(&issued);
    verify_audit_scope(&work, token, found).await;
    let update = enqueue(&work, PVE_01, (false, Actor::for_tests()))
        .await
        .unwrap();
    finish(&work, &daemon, ("application_apply", "failed")).await;
    let cursor = verify_pages(&work, token, install.id.to_string(), update.id.to_string()).await;
    verify_scope_denials(&work, token, &cursor).await;

    let removed = work.daemons.operate(
        "mutation($input: ApplicationRemoveInput!) { queueApplicationRemove(input: $input) { id } }",
        json!({"input":{"applicationId":APPLICATION}}),
    ).await;
    assert!(
        removed["data"]["queueApplicationRemove"]["id"].is_string(),
        "{removed}"
    );
    finish(&work, &daemon, ("application_remove", "done")).await;
    let after_removal = summary(&work, token, (PVE_01, cursor.clone())).await;
    assert_eq!(after_removal, json!({"data":{"chosen":null}}));

    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    finish(&work, &daemon, ("application_apply", "done")).await;
    assert_eq!(
        summary(&work, token, (PVE_01, cursor.clone())).await,
        after_removal
    );
    let fresh = key(&work, "new-scope", true).await;
    let fresh = bearer(&fresh);
    assert_eq!(
        code(&summary(&work, fresh, (PVE_01, cursor)).await),
        "VALIDATION"
    );
    let latest = summary(&work, fresh, (PVE_01, Value::Null)).await;
    assert_eq!(latest["data"]["chosen"]["nodes"][0]["kind"], "INSTALL");
    assert_eq!(latest["data"]["chosen"]["pageInfo"]["hasNextPage"], false);
}

async fn verify_pages(work: &Work, token: &str, install: String, update: String) -> Value {
    let page = summary(work, token, (PVE_01, Value::Null)).await;
    let result = &page["data"]["chosen"];
    let row = &result["nodes"][0];
    assert_eq!(row["kind"], "UPDATE", "{page}");
    assert_eq!(row["reason"], "limit_disk");
    assert_eq!(row["state"], "FAILED");
    assert!(row["id"].as_str().unwrap().starts_with("ah82_"));
    assert!(!page.to_string().contains(&update));
    let cursor = result["pageInfo"]["endCursor"].clone();
    assert_eq!(result["pageInfo"]["hasNextPage"], true);
    let more = summary(work, token, (PVE_01, cursor.clone())).await;
    assert_eq!(more["data"]["chosen"]["nodes"][0]["kind"], "INSTALL");
    assert!(!more.to_string().contains(&install));
    cursor
}

async fn verify_scope_denials(work: &Work, token: &str, cursor: &Value) {
    let wrong = summary(work, token, (super::DOCKER_HOST, json!("malformed"))).await;
    assert_eq!(wrong, json!({"data":{"chosen":null}}));
    let sibling = key(work, "sibling-scope", true).await;
    assert_eq!(
        code(&summary(work, bearer(&sibling), (PVE_01, cursor.clone())).await),
        "VALIDATION"
    );
    let ordinary = key(work, "ordinary", false).await;
    assert_eq!(
        code(&summary(work, bearer(&ordinary), (PVE_01, Value::Null)).await),
        "FORBIDDEN"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h82_retired_work_cannot_dispatch_or_activate_a_replacement(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let supported = hosting(PVE_01, &json!([]));
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    let (status, claimed) = work.claim(&daemon, &supported).await;
    assert_eq!(status, StatusCode::OK);
    preparing(&work, &daemon, &claimed).await;
    enqueue(&work, PVE_01, (false, Actor::for_tests()))
        .await
        .unwrap();
    sqlx::query("UPDATE jobs.application_machines SET history_generation = gen_random_uuid()")
        .execute(&pool)
        .await
        .unwrap();
    for phase in ["running", "finishing"] {
        assert_eq!(
            work.report(&daemon, &report_of(&claimed, phase)).await.0,
            StatusCode::OK
        );
    }
    let mut done = final_report(&claimed, "done");
    done["result"]["health"] = json!("healthy");
    assert_eq!(work.report(&daemon, &done).await.0, StatusCode::OK);
    assert_eq!(code(&key(&work, "retired", true).await), "VALIDATION");
    assert_eq!(
        work.claim(&daemon, &supported).await.0,
        StatusCode::NO_CONTENT
    );
}
