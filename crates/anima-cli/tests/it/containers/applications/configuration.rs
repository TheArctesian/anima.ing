//! H89 sends only the exact read projection and preserves scoped refusals.

mod diff;
mod restart;
use serde_json::{Value, json};

use super::super::selection;
use crate::kit::{
    Anima, Outcome,
    fake_hub::{FakeHub, data, refusal},
};
use crate::mcp::session::{API_KEY, Desk, LOGIN_TOKEN, after_sign_in, hub_holding};

const APPLICATION: &str = "0190a000-0000-7000-8002-000000000011";
const DEVICE: &str = "0190a000-0000-7000-8002-000000000101";
const OTHER: &str = "0190a000-0000-7000-8002-000000000102";
const TOOL: &str = "anima_application_config";
const QUERY: &str = "ApplicationConfiguration";
const CANARY: &str = "synthetic-private-compose-canary";

fn observation((device, limit): (&str, &str)) -> Value {
    data(json!({"managedApplicationConfig": {
        "applicationId": APPLICATION, "deviceId": device, "state": "RECORDED", "compose": CANARY,
        "recorded": {
            "version": "0190a000-0000-7000-8002-000000000021", "recordedAt": "2026-12-11T12:00:00Z",
            "services": [{"service":"worker", "environment":CANARY,
                "restartPolicy":{"mode":"ON_FAILURE", "failureLimit":limit}}]
        }
    }}))
}

async fn cli(hub: &FakeHub, token: &str, flags: &[&str]) -> Outcome {
    let line = format!(
        "application config {APPLICATION} --device {DEVICE} {}",
        flags.join(" ")
    );
    hub.operator(token).run(&line).await
}

fn assert_projection(query: &str) {
    let root = selection::root(
        query,
        "managedApplicationConfig",
        &["applicationId", "deviceId"],
    );
    assert_eq!(
        selection::children(&root),
        ["applicationId", "deviceId", "state", "recorded"]
    );
    let recorded = selection::child(&root, "recorded");
    assert_eq!(
        selection::children(recorded),
        ["version", "recordedAt", "services"]
    );
    let services = selection::child(recorded, "services");
    assert_eq!(selection::children(services), ["service", "restartPolicy"]);
    let policy = selection::child(services, "restartPolicy");
    assert_eq!(selection::children(policy), ["mode", "failureLimit"]);
}

#[tokio::test]
async fn h89_cli_and_mcp_share_the_exact_read_and_hide_private_fields() {
    let hub = hub_holding(json!(["APPLICATION_CONFIGURATION"])).await;
    hub.answer(QUERY, observation((DEVICE, "3")))
        .answer(QUERY, observation((DEVICE, "3")));
    let output = cli(&hub, API_KEY, &["--json"]).await;
    output.succeeds();
    assert!(!output.stdout.contains(CANARY));
    assert_eq!(
        output.json()["configuration"]["recorded"]["services"][0]["restartPolicy"]["failureLimit"],
        "3"
    );
    let reliability = &output.json()["reliability"];
    assert_eq!(reliability["downtimeThresholdSeconds"], 900);
    assert_eq!(reliability["downtimeThresholdIsDefault"], true);
    assert_eq!(reliability["downtimeOverrideSeconds"], Value::Null);
    assert_eq!(reliability["action"]["supervisorRestartsExit"], true);
    assert_eq!(reliability["action"]["rollsBack"], false);
    assert_eq!(reliability["action"]["movesWorkload"], false);
    assert_eq!(reliability["activeFailover"], "health_check_restart");
    assert_eq!(reliability["methods"].as_array().map(Vec::len), Some(5));
    assert_eq!(reliability["methods"][0]["wired"], true);
    assert_eq!(reliability["methods"][1]["wired"], false);
    let mut session = Desk::new().open(&hub, API_KEY, &["--read-only"]).await;
    assert!(session.tool_names().await.iter().any(|name| name == TOOL));
    let response = session
        .tool(TOOL, json!({"applicationId":APPLICATION,"deviceId":DEVICE}))
        .await;
    assert_eq!(response, output.json());
    session.end(API_KEY).await;
    let calls = after_sign_in(&hub);
    assert_eq!(calls.len(), 2);
    for call in calls {
        assert_eq!(call.operation, QUERY);
        assert_eq!(
            call.variables,
            json!({"applicationId":APPLICATION,"deviceId":DEVICE})
        );
        assert_projection(&call.query);
    }
}

#[tokio::test]
async fn h89_cli_preserves_unavailable_and_refuses_other_machines() {
    let hub = FakeHub::start().await;
    hub.answer(QUERY, data(json!({"managedApplicationConfig":null})))
        .answer(QUERY, observation((OTHER, "3")))
        .answer(
            QUERY,
            refusal(
                "FORBIDDEN",
                "This credential cannot read application configuration.",
            ),
        );
    let unavailable = cli(&hub, LOGIN_TOKEN, &["--json"]).await;
    unavailable.succeeds();
    assert!(unavailable.json()["configuration"].is_null());
    assert_eq!(
        unavailable.json()["reliability"]["downtimeThresholdSeconds"],
        900
    );
    assert_eq!(
        unavailable.json()["reliability"]["action"]["supervisorRestartsExit"],
        false
    );
    assert_eq!(
        unavailable.json()["reliability"]["action"]["movesWorkload"],
        false
    );
    let wrong = cli(&hub, LOGIN_TOKEN, &["--json"]).await;
    assert_ne!(wrong.code, 0, "{wrong:?}");
    assert!(!wrong.stdout.contains(CANARY));
    cli(&hub, API_KEY, &["--json"]).await.exits(5);
    let calls = after_sign_in(&hub);
    assert_eq!(calls.len(), 3);
    assert!(calls.iter().all(|call| call.operation == QUERY));
}

#[tokio::test]
async fn h89_history_permission_does_not_grant_configuration() {
    let hub = hub_holding(json!(["APPLICATION_HISTORY"])).await;
    let mut session = Desk::new().open(&hub, API_KEY, &["--read-only"]).await;
    assert!(!session.tool_names().await.iter().any(|name| name == TOOL));
    session
        .refused(TOOL, json!({"applicationId":APPLICATION,"deviceId":DEVICE}))
        .await;
    session.end(API_KEY).await;
    assert!(after_sign_in(&hub).is_empty());
}

#[tokio::test]
async fn h89_explicit_zero_renders_uncapped_and_json_preserves_the_declaration() {
    let hub = FakeHub::start().await;
    hub.answer(QUERY, observation((DEVICE, "0")));
    let readable = cli(&hub, LOGIN_TOKEN, &[]).await;
    readable.succeeds().prints(&["On failure (no retry limit)"]);
    assert!(!readable.stdout.contains("0 retries"));
    let machine = cli(&hub, LOGIN_TOKEN, &["--json"]).await;
    machine.succeeds();
    assert_eq!(
        machine.json()["configuration"]["recorded"]["services"][0]["restartPolicy"]["failureLimit"],
        "0"
    );
}
