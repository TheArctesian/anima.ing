//! A terminal transfer failure and removal keep the library and a second machine's copy (H97).

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{REMOVE, TAG, Work, copies, done, pull_for, report, seed_library};
use crate::daemon::harness::{DOCKER_HOST, PVE_01};
use crate::jobs::model::{hardware_on, model_claim_for};

async fn enrolled(work: &Work, device: &str) -> String {
    let token = work.daemons.token_for(device).await;
    let (status, _) = work
        .claim(&token, &model_claim_for(device, &json!([])))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    hardware_on(work, device).await;
    token
}

async fn claimed(work: &Work, (device, token): (&str, &str), kind: &str, copy: &Value) -> Value {
    let (status, item) = work
        .claim(token, &model_claim_for(device, &json!([])))
        .await;
    assert_eq!(status, StatusCode::OK, "{item}");
    assert_eq!(item["type"], kind);
    assert_eq!(&item["parameters"]["copy"], copy);
    item
}

async fn report_state(work: &Work, token: &str, item: &Value, (state, body): (&str, &Value)) {
    let (status, reply) = work.report(token, &report(item, state, body)).await;
    assert_eq!(status, StatusCode::OK, "{state}: {reply}");
}

async fn interrupted(work: &Work, token: &str, copy: &Value) {
    let item = claimed(work, (PVE_01, token), "model_pull", copy).await;
    report_state(work, token, &item, ("preparing", &json!({}))).await;
    let partial = json!({ "progress": { "bytes": 37, "totalBytes": 100, "bytesPerSecond": 10 } });
    report_state(work, token, &item, ("running", &partial)).await;
    let downloading = copies(work).await;
    assert_eq!(downloading[0]["id"], *copy);
    assert_eq!(downloading[0]["state"], "DOWNLOADING");
    assert_eq!(downloading[0]["progress"]["bytes"], 37.0);

    let failure = json!({ "result": { "outcome": "failed", "cause": "fetch_failed", "seconds": 4,
        "cleanup": { "isolation": "none", "checkout": "none", "secrets": "none", "keychain": "none" } } });
    report_state(work, token, &item, ("failed", &failure)).await;
    let failed = copies(work).await;
    assert_eq!(failed[0]["state"], "FAILED");
    assert_eq!(failed[0]["reason"], "fetch_failed");
    assert_eq!(failed[0]["progress"], Value::Null);
}

async fn finished(work: &Work, token: &str, item: &Value, result: &Value) {
    for state in ["preparing", "running", "finishing"] {
        report_state(work, token, item, (state, &json!({}))).await;
    }
    report_state(work, token, item, ("done", result)).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h97_an_interrupted_copy_and_its_removal_leave_the_other_machine_and_library(pool: PgPool) {
    seed_library(&pool).await;
    let work = Work::new(&pool).await;
    let a = enrolled(&work, PVE_01).await;
    let b = enrolled(&work, DOCKER_HOST).await;
    let address = format!("qwen3:{TAG}");

    let first = pull_for(&work, PVE_01, &address).await;
    let one = &first["data"]["pullModel"]["id"];
    assert!(one.is_string(), "{first}");
    interrupted(&work, &a, one).await;

    let second = pull_for(&work, DOCKER_HOST, &address).await;
    let two = &second["data"]["pullModel"]["id"];
    assert!(two.is_string(), "{second}");
    assert_ne!(one, two);
    let item = claimed(&work, (DOCKER_HOST, &b), "model_pull", two).await;
    finished(&work, &b, &item, &done(two, "downloaded")).await;

    let removal = work.daemons.operate(REMOVE, json!({ "id": one })).await;
    assert_eq!(
        removal["data"]["removeModelCopy"]["state"], "REMOVING",
        "{removal}"
    );
    let item = claimed(&work, (PVE_01, &a), "copy_delete", one).await;
    finished(&work, &a, &item, &done(one, "failed")).await;

    let remaining = copies(&work).await;
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0]["id"], *two);
    assert_eq!(remaining[0]["place"]["id"], DOCKER_HOST);
    assert_eq!(remaining[0]["state"], "DOWNLOADED");

    let library = work
        .daemons
        .operate(
            r#"{ libraryModel(name: "qwen3") { name variants { address } } }"#,
            json!({}),
        )
        .await;
    assert_eq!(
        library["data"]["libraryModel"]["variants"][0]["address"],
        address
    );
}
