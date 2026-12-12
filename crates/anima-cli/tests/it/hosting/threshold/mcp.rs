use serde_json::{Value, json};

use crate::{
    kit::fake_hub::{data, refusal},
    mcp::session::{API_KEY, Desk, hub, hub_holding},
};

use super::{CALLER, DEVICE, REQUEST, observation, prepare, request, run};

const LIST: &str = "anima_device_threshold_list";
const PREPARE: &str = "anima_device_threshold_prepare";
const STATUS: &str = "anima_device_threshold_status";

#[tokio::test]
async fn h125_mcp_uses_the_cli_documents_and_exact_scoped_projection() {
    let hub = hub_holding(json!(["DEVICE_THRESHOLD_REQUEST"])).await;
    hub.answer(
        "DeviceThresholdList",
        data(json!({ "deviceThresholdAlerts": [observation()] })),
    );
    hub.answer(
        "DeviceThresholdPrepare",
        data(json!({ "prepareDeviceThresholdChange": request() })),
    );
    hub.answer(
        "DeviceThresholdStatus",
        data(json!({ "deviceThresholdChange": request() })),
    );

    let list = run(&hub, &["list", DEVICE]).await;
    let prepared = prepare(&hub).await;
    let status = run(&hub, &["status", REQUEST]).await;
    assert_eq!((list.code, prepared.code, status.code), (0, 0, 0));
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let names = session.tool_names().await;
    for name in [LIST, PREPARE, STATUS] {
        assert!(names.iter().any(|candidate| candidate == name), "{names:?}");
    }

    let observed = session.call(LIST, json!({ "deviceId": DEVICE })).await;
    assert_eq!(result(&observed), &list.json());
    let pending = session
        .call(
            PREPARE,
            json!({
                "deviceId": DEVICE, "requestId": CALLER,
                "change": { "operation": "create", "metric": "cpu",
                            "criteria": { "thresholdBasisPoints": 7500 } },
            }),
        )
        .await;
    assert_eq!(result(&pending), &prepared.json());
    let receipt = session.call(STATUS, json!({ "requestId": REQUEST })).await;
    assert_eq!(result(&receipt), &status.json());
    session.finish().await;
    let calls = hub.seen();
    for operation in [
        "DeviceThresholdList",
        "DeviceThresholdPrepare",
        "DeviceThresholdStatus",
    ] {
        let matched: Vec<_> = calls
            .iter()
            .filter(|call| call.operation == operation)
            .collect();
        assert_eq!(matched.len(), 2, "{operation}");
        assert_eq!(matched[0].query, matched[1].query, "{operation}");
        assert_eq!(matched[0].variables, matched[1].variables, "{operation}");
    }
}

#[tokio::test]
async fn h125_mcp_hides_ungranted_tools_and_preserves_read_only_sessions() {
    let ordinary = hub().await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&ordinary, API_KEY, &[]).await;
    let names = session.tool_names().await;
    assert!(
        names
            .iter()
            .all(|name| ![LIST, PREPARE, STATUS].contains(&name.as_str()))
    );
    let blocked = session.call(LIST, json!({ "deviceId": DEVICE })).await;
    assert_eq!(blocked["isError"], true, "{blocked}");
    session.finish().await;
    assert!(
        ordinary
            .seen()
            .iter()
            .all(|call| matches!(call.operation.as_str(), "Me" | "KeyPermissions"))
    );

    let scoped = hub_holding(json!(["DEVICE_THRESHOLD_REQUEST"])).await;
    scoped.answer(
        "DeviceThresholdList",
        refusal("NOT_FOUND", "That threshold scope is unavailable."),
    );
    let (mut read_only, _) = desk.start(&scoped, API_KEY, &["--read-only"]).await;
    let listed = read_only.tool_names().await;
    assert!(listed.iter().any(|name| name == LIST));
    assert!(listed.iter().any(|name| name == STATUS));
    assert!(!listed.iter().any(|name| name == PREPARE));
    let foreign = read_only.call(LIST, json!({ "deviceId": CALLER })).await;
    assert_eq!(foreign["isError"], true, "{foreign}");
    read_only.finish().await;
    let calls = scoped.seen();
    let reads: Vec<_> = calls
        .iter()
        .filter(|call| call.operation == "DeviceThresholdList")
        .collect();
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].variables, json!({ "deviceId": CALLER }));
}

fn result(answer: &Value) -> &Value {
    assert_eq!(answer["isError"], false, "{answer}");
    &answer["structuredContent"]
}
