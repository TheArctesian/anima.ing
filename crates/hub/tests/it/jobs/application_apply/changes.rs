//! H179: application changes by installation. The tests whose name has `model` run a test model
//! of a proposed check, not production code: the fixture `application_changes.sql` attaches a
//! candidate preview check and an uncertain-outcome fence to the real queue transactions with
//! triggers. Assumptions of the model: one row of `h179.approval` stands in for a preview ID in
//! the mutation input; a preview is a row that the test makes from the real binding or adopted
//! list; a refusal raises, so the Hub answers INTERNAL, and a sequence keeps the reason; the
//! machine side of the proposal is not modelled; one Hub runs. Section 10 of
//! docs/research/hosting/h179-change-review.md gives them all. Delete the model, the fixture and
//! the model tests when the real preview receipt and outcome fence (T2 and T3 of that record) land
//! with their own tests. The other tests run production code only.
mod adopted;
mod back;
mod removal;
mod settings;

use anima_hub::work::jobs;
use chrono::{DateTime, Utc};

use super::{
    APPLICATION, Actor, PgPool, StatusCode, TimeDelta, Uuid, Value, Work, enqueue, final_report,
    hosting, json, preparing, report_of,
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

/// The machine says nothing more. The Hub ends the attempt `orphan` when `limits.seconds` and
/// 5 minutes have passed since the claim (K10 Section 7, "The end of a container item").
async fn silence(work: &Work, limit_seconds: i64) {
    work.daemons
        .clock
        .advance(TimeDelta::seconds(limit_seconds + 301));
    assert!(jobs::end_lost(work.queue(), work.now()).await.unwrap() >= 1);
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

/// The model: the preview of a removal of the current installation that the Hub would issue at
/// `at`. It shows the flags `(images, volumes)`, in the order of `removal`.
async fn removal_preview(
    pool: &PgPool,
    device: &str,
    flags: (bool, bool),
    at: DateTime<Utc>,
) -> Uuid {
    issue(pool, ("remove", device), Some(flags), at).await
}

/// The model: the preview of a rollback of the current installation that the Hub would issue at
/// `at`.
async fn back_preview(pool: &PgPool, device: &str, at: DateTime<Utc>) -> Uuid {
    issue(pool, ("back", device), None, at).await
}

async fn issue(
    pool: &PgPool,
    (kind, device): (&str, &str),
    flags: Option<(bool, bool)>,
    at: DateTime<Utc>,
) -> Uuid {
    sqlx::query_scalar("SELECT h179.preview_installation($1, $2::uuid, $3::uuid, $4, $5, $6)")
        .bind(kind)
        .bind(APPLICATION)
        .bind(device)
        .bind(at)
        .bind(flags.map(|(_, volumes)| volumes))
        .bind(flags.map(|(images, _)| images))
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The model: the operator approves `preview` with this mutation. With no preview, the mutation
/// is ordinary work of today and the model does not apply.
async fn approve(work: &Work, preview: Option<Uuid>, (query, variables): (&str, Value)) -> Value {
    sqlx::query("SELECT setval('h179.last_refusal', 1, false)")
        .execute(&work.pool)
        .await
        .unwrap();
    if let Some(preview) = preview {
        sqlx::query("INSERT INTO h179.approval VALUES ($1)")
            .bind(preview)
            .execute(&work.pool)
            .await
            .unwrap();
    }
    let answer = work.daemons.operate(query, variables).await;
    sqlx::query("DELETE FROM h179.approval")
        .execute(&work.pool)
        .await
        .unwrap();
    answer
}

/// The reason of the last refusal of the model, or `None`.
async fn refusal(pool: &PgPool) -> Option<String> {
    sqlx::query_scalar(
        "SELECT CASE WHEN is_called THEN (h179.reasons())[last_value] END FROM h179.last_refusal",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

/// The model refused the approval, and the queue transaction left no job of `work_type`.
async fn refused(work: &Work, answer: &Value, (reason, work_type, jobs): (&str, &str, i64)) {
    assert_eq!(code(answer), "INTERNAL", "{answer}");
    assert_eq!(refusal(&work.pool).await.as_deref(), Some(reason));
    assert_eq!(count(&work.pool, work_type).await, jobs);
}

async fn count(pool: &PgPool, work_type: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM jobs.jobs WHERE work_type = $1")
        .bind(work_type)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The receipt of `preview`: the job that its one approval queued.
async fn receipt(pool: &PgPool, preview: Uuid) -> Option<Uuid> {
    sqlx::query_scalar("SELECT job_id FROM h179.previews WHERE id = $1")
        .bind(preview)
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
