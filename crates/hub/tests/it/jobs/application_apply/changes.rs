//! H179: application changes by installation. The tests run production code only. The review is in
//! docs/research/hosting/h179-change-review.md.
mod back;
mod removal;
mod settings;

use super::{
    APPLICATION, Actor, PgPool, StatusCode, TimeDelta, Value, Work, enqueue, final_report, hosting,
    json, preparing, report_of,
};

const REMOVE: &str = "mutation($input: ApplicationRemoveInput!) {
    queueApplicationRemove(input: $input) { id deviceId state } }";
const BACK: &str =
    "mutation($id: ID!) { queueApplicationBack(applicationId: $id) { id deviceId state } }";

fn removal(images: bool, volumes: bool) -> Value {
    json!({"input":{"applicationId":APPLICATION,"images":images,"volumes":volumes}})
}

fn back() -> Value {
    json!({"id":APPLICATION})
}

fn code(answer: &Value) -> &Value {
    &answer["errors"][0]["extensions"]["code"]
}

/// Claim the next item that `offer` takes and report it running.
async fn start(work: &Work, daemon: &str, offer: &Value) -> Value {
    let (status, item) = work.claim(daemon, offer).await;
    assert_eq!(status, StatusCode::OK, "{item}");
    assert_eq!(item["type"], offer["types"][0]);
    preparing(work, daemon, &item).await;
    let running = work.report(daemon, &report_of(&item, "running")).await;
    assert_eq!(running.0, StatusCode::OK, "{running:?}");
    item
}

fn offer(device: &str, kind: &str) -> Value {
    let mut offer = hosting(device, &json!([]));
    offer["types"] = json!([kind]);
    offer
}

/// The machine ends a running item well.
async fn done(work: &Work, daemon: &str, item: &Value) {
    let finishing = work.report(daemon, &report_of(item, "finishing")).await;
    assert_eq!(finishing.0, StatusCode::OK, "{finishing:?}");
    let mut result = final_report(item, "done");
    if item["type"] != "application_remove" {
        result["result"]["health"] = json!("healthy");
    }
    if item["type"] == "application_back" {
        result["result"]["dataNotRestored"] = json!(false);
    }
    let answer = work.report(daemon, &result).await;
    assert_eq!(answer.0, StatusCode::OK, "{answer:?}");
}

async fn settle(work: &Work, (daemon, device): (&str, &str), kind: &str) {
    let item = start(work, daemon, &offer(device, kind)).await;
    done(work, daemon, &item).await;
}

/// The daemon starts again and claims with no item in `holds`. The Hub ends each item that it
/// held as `failed` with the cause `orphan` at once (K10 Section 7): the engine may have done
/// part of it.
async fn restarted(work: &Work, daemon: &str, device: &str) {
    let answer = work.claim(daemon, &offer(device, "container_action")).await;
    assert_eq!(answer.0, StatusCode::NO_CONTENT, "{answer:?}");
}

/// A verified installation of the fixture application on `device`; returns the daemon token.
async fn installed(work: &Work, device: &str) -> String {
    let daemon = work.daemons.token_for(device).await;
    enqueue(work, device, (true, Actor::for_tests()))
        .await
        .unwrap();
    settle(work, (&daemon, device), "application_apply").await;
    daemon
}

/// The operator removes the installation and installs the same application ID on `device`.
async fn replaced(work: &Work, (daemon, from): (&str, &str), device: &str) -> String {
    let queued = work.daemons.operate(REMOVE, removal(false, false)).await;
    assert_eq!(
        queued["data"]["queueApplicationRemove"]["state"], "queued",
        "{queued}"
    );
    settle(work, (daemon, from), "application_remove").await;
    installed(work, device).await
}

async fn count(pool: &PgPool, work_type: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM jobs.jobs WHERE work_type = $1")
        .bind(work_type)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn api_key(work: &Work) -> String {
    let request = "mutation($input:ApiKeyInput!){ createApiKey(input:$input){ secret } }";
    let variables = json!({"input":{
        "name":"h179-write", "scope":"WRITE", "madeFor":"USER",
        "expiresAt": work.now() + TimeDelta::days(30)
    }});
    let granted = work.daemons.operate(request, variables).await;
    granted["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap_or_else(|| panic!("no key: {granted}"))
        .to_owned()
}
