//! `startAgentSession` on any device (THR-291, task TH221): the hub picks a node that offers a
//! folder of the project and takes work, a retry goes to the machine of the first start, a device
//! or a folder with `anyDevice` is VALIDATION, and with no machine the start is UNAVAILABLE with
//! the sentence of K1.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    post,
    session_starts::{code, ready},
};
use crate::daemon::harness::PVE_01;

const START: &str = "mutation($input: AgentSessionStartInput!) {
    startAgentSession(input: $input) { launch state firstCommand }
}";

fn anywhere(launch: &str, extra: &Value) -> Value {
    let mut input = json!({
        "launch": launch, "anyDevice": true, "program": "codex",
        "project": "github.com/acme/app", "prompt": "Synthetic any-device prompt",
    });
    for (key, value) in extra.as_object().unwrap() {
        input[key] = value.clone();
    }
    json!({ "input": input })
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn thr_291_any_device_starts_on_the_node_that_offers_the_project(pool: PgPool) {
    let (daemons, token) = ready(&pool, "on").await;
    let launch = "00000000-0000-4000-8000-000000000e01";
    let started = daemons.operate(START, anywhere(launch, &json!({}))).await;
    assert_eq!(
        started["data"]["startAgentSession"]["state"], "queued",
        "{started}"
    );
    let retry = daemons.operate(START, anywhere(launch, &json!({}))).await;
    assert_eq!(
        retry["data"]["startAgentSession"]["firstCommand"],
        started["data"]["startAgentSession"]["firstCommand"],
        "a retry goes to the machine of the first start: {retry}"
    );
    let (status, work) = post(
        &daemons,
        &token,
        "/work/v1/claim",
        json!({
            "device": PVE_01, "switch": "on", "threads": "on",
            "types": ["agent_thread"], "kinds": ["person"], "os": "linux",
            "architecture": "x86_64", "free": {"slots": 1, "memoryBytes": 0, "diskBytes": 0},
            "threadTargets": [{"project": super::PROJECT, "folder": "/var/code/example", "program": "codex"}]
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{work}");
    assert_eq!(work["parameters"]["folder"], "/var/code/example");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn thr_291_any_device_with_a_device_or_a_folder_is_refused(pool: PgPool) {
    let (daemons, _) = ready(&pool, "on").await;
    for (n, extra) in [
        json!({ "device": PVE_01 }),
        json!({ "folder": "/var/code/example" }),
    ]
    .iter()
    .enumerate()
    {
        let launch = format!("00000000-0000-4000-8000-000000000f0{n}");
        let refused = daemons.operate(START, anywhere(&launch, extra)).await;
        assert_eq!(code(&refused), "VALIDATION", "{refused}");
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn thr_291_with_no_machine_the_start_is_unavailable(pool: PgPool) {
    let (daemons, _) = ready(&pool, "off").await;
    let refused = daemons
        .operate(
            START,
            anywhere("00000000-0000-4000-8000-000000000e11", &json!({})),
        )
        .await;
    assert_eq!(code(&refused), "UNAVAILABLE", "{refused}");
    assert_eq!(
        refused["errors"][0]["message"], "No machine can take this session now.",
        "{refused}"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn thr_342_a_start_with_an_account_never_goes_to_the_sign_in_of_a_node(pool: PgPool) {
    let (daemons, _) = ready(&pool, "on").await;
    let account = json!({ "account": "0190a000-0000-7000-8000-00000000acc9" });
    let launch = "00000000-0000-4000-8000-000000000e21";
    let refused = daemons.operate(START, anywhere(launch, &account)).await;
    assert_eq!(
        code(&refused),
        "UNAVAILABLE",
        "the hub has no runner: {refused}"
    );
}
