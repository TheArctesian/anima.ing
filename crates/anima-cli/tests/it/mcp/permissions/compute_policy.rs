//! The model-work policy and the local work switch through the CLI and MCP (H71).
use serde_json::{Value, json};

use crate::kit::{
    Anima, Outcome,
    fake_hub::{FakeHub, data},
};

use crate::mcp::session::{API_KEY, Desk, LOGIN_TOKEN, assert_protocol_only, hub_holding};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000002";
const HOURS: &str = "22:00-07:00";
const ZONE: &str = "America/Los_Angeles";
const UPDATE: &[&str] = &[
    "compute",
    "policy",
    "set",
    DEVICE,
    "--json",
    "--memory-share",
    "60",
    "--quiet-hours",
    HOURS,
    "--time-zone",
    ZONE,
    "--mains-only",
    "false",
    "--idle-only",
    "true",
];

fn original() -> Value {
    json!({
        "device": { "id": DEVICE, "name": "nas" }, "memorySharePercent": 100,
        "diskSharePercent": 75, "quietHours": null, "mainsOnly": true, "idleOnly": false, "localOnly": true,
        "isDefault": true, "takesModelWork": false, "stopReason": "SWITCH_OFF"
    })
}

fn settings() -> Value {
    json!({
        "memorySharePercent": 60, "diskSharePercent": 75, "mainsOnly": false, "idleOnly": true,
        "quietHours": { "start": "22:00", "end": "07:00", "timeZone": ZONE }
    })
}

async fn anima(hub: &FakeHub, command: &[&str]) -> Outcome {
    let mut words = command.to_vec();
    words.extend(["--hub", hub.origin.as_str()]);
    Anima::new()
        .with("ANIMA_TOKEN", LOGIN_TOKEN)
        .run(&words)
        .await
}

#[tokio::test]
async fn h71_compute_policy_reads_and_updates_the_same_machine_through_cli_and_mcp() {
    let hub = hub_holding(json!(["DEVICE_POLICY"])).await;
    hub.answer(
        "DevicePolicies",
        data(json!({ "devicePolicies": [original()] })),
    );
    let mut saved = original();
    saved
        .as_object_mut()
        .unwrap()
        .extend(settings().as_object().unwrap().clone());
    saved["isDefault"] = json!(false);
    hub.answer("SetDevicePolicy", data(json!({ "setDevicePolicy": saved })));
    let (mut session, _) = Desk::new().start(&hub, API_KEY, &["--allow-write"]).await;

    let shown = anima(&hub, &["compute", "policy", "show", DEVICE, "--json"]).await;
    assert_eq!(shown.code, 0, "{shown:?}");
    let read = session
        .call("anima_compute_policy_list", json!({ "device": DEVICE }))
        .await;
    assert_eq!(read["isError"], false, "{read}");
    assert_eq!(read["structuredContent"]["policies"], shown.json());
    assert_eq!(shown.json(), json!([original()]));

    let changed = anima(&hub, UPDATE).await;
    let mut arguments = settings();
    arguments["device"] = json!(DEVICE);
    arguments
        .as_object_mut()
        .unwrap()
        .remove("diskSharePercent");
    let written = session.call("anima_compute_policy_set", arguments).await;
    assert_eq!(changed.code, 0, "{changed:?}");
    assert_eq!(written["isError"], false, "{written}");
    assert_eq!(written["structuredContent"]["policy"], changed.json());
    assert_eq!(changed.json(), saved);
    assert_eq!(saved["stopReason"], "SWITCH_OFF");
    assert_eq!(saved["takesModelWork"], false);
    let writes: Vec<_> = hub
        .seen()
        .into_iter()
        .filter(|call| call.operation == "SetDevicePolicy")
        .collect();
    assert_eq!(writes.len(), 2);
    let mut unchanged = settings();
    unchanged["localOnly"] = Value::Null;
    for call in writes {
        assert_eq!(
            call.variables,
            json!({ "deviceId": DEVICE, "input": unchanged })
        );
    }
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}

#[tokio::test]
async fn h71_compute_policy_rejects_two_quiet_hours_changes_before_reading_or_writing_policy() {
    let hub = hub_holding(json!(["DEVICE_POLICY"])).await;
    let (mut session, _) = Desk::new().start(&hub, API_KEY, &["--allow-write"]).await;
    let mut arguments = settings();
    arguments["device"] = json!(DEVICE);
    arguments["noQuietHours"] = json!(true);
    let response = session.call("anima_compute_policy_set", arguments).await;
    assert_eq!(response["isError"], true, "{response}");
    assert!(
        response["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Give quietHours")
    );
    assert!(
        hub.seen()
            .iter()
            .all(|call| matches!(call.operation.as_str(), "Me" | "KeyPermissions"))
    );
    session.finish().await;
}

#[tokio::test]
async fn rng_001_person_can_change_peer_participation_but_mcp_cannot() {
    let hub = hub_holding(json!(["DEVICE_POLICY"])).await;
    hub.answer(
        "DevicePolicies",
        data(json!({"devicePolicies":[original()]})),
    );
    let mut saved = original();
    saved["localOnly"] = json!(false);
    hub.answer("SetDevicePolicy", data(json!({"setDevicePolicy":saved})));
    let (mut session, _) = Desk::new().start(&hub, API_KEY, &["--allow-write"]).await;
    let refused = session
        .call(
            "anima_compute_policy_set",
            json!({"device":DEVICE, "localOnly":false}),
        )
        .await;
    assert_eq!(refused["isError"], true, "{refused}");
    let changed = anima(
        &hub,
        &[
            "compute",
            "policy",
            "set",
            DEVICE,
            "--local-only",
            "false",
            "--json",
        ],
    )
    .await;
    assert_eq!(changed.code, 0, "{changed:?}");
    assert_eq!(changed.json(), saved);
    let writes: Vec<_> = hub
        .seen()
        .into_iter()
        .filter(|call| call.operation == "SetDevicePolicy")
        .collect();
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].variables["input"]["localOnly"], false);
    session.finish().await;
}
