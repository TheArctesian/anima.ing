use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data};
use crate::mcp::session::{API_KEY, Desk, LOGIN_TOKEN, hub, hub_holding};

use super::DEVICE;

const APPLICATION: &str = "0190a000-0000-7000-8002-000000000004";
const TOOL: &str = "anima_application_applies";

fn page(cursor: Option<&str>) -> Value {
    data(json!({
        "hostingApplyRecovery": {
            "rows": [{
                "operationId": "0190a000-0000-7000-8002-000000000005",
                "requestId": null, "applicationId": APPLICATION, "deviceId": DEVICE,
                "queuedAt": "2026-12-11T18:00:00Z", "source": "DIRECT",
                "state": "FAILED", "failure": "APPLY_FAILED", "observedHealth": null
            }],
            "nextCursor": cursor,
        }
    }))
}

#[tokio::test]
async fn h77_cli_and_mcp_recover_the_same_operation_and_continuation() {
    let hub = hub().await;
    hub.answer("HostingApplyRecovery", page(Some("sealed-cursor")));
    hub.answer("HostingApplyRecovery", page(Some("sealed-cursor")));
    hub.answer("HostingApplyRecovery", page(None));
    let run = hub.operator(LOGIN_TOKEN).run(&format!("containers applies {DEVICE} --recover --application {APPLICATION} --state failed --source direct --first 1 --json")).await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.json()["nextCursor"], "sealed-cursor");

    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow" }));
    let mut session = desk.open(&hub, LOGIN_TOKEN, &[]).await;
    let mut filter = json!({
        "recover": true, "device": DEVICE, "application": APPLICATION,
        "state": "failed", "source": "direct", "first": 1,
    });
    assert_eq!(session.tool(TOOL, filter.clone()).await, run.json());
    filter["after"] = json!("sealed-cursor");
    let following = session.tool(TOOL, filter).await;
    assert!(following.get("nextCursor").is_none());
    session.end(LOGIN_TOKEN).await;
    let reads: Vec<_> = hub
        .seen()
        .into_iter()
        .filter(|call| call.operation == "HostingApplyRecovery")
        .collect();
    assert_eq!(reads.len(), 3);
    assert_eq!(reads[0].variables, reads[1].variables);
    assert_eq!(reads[2].variables["input"]["after"], "sealed-cursor");
    assert!(
        reads
            .iter()
            .all(|call| !call.query.contains("log") && !call.query.contains("reason"))
    );
}

#[tokio::test]
async fn h127_cli_and_mcp_keep_the_settled_handoff_identity_and_health() {
    let hub = hub_holding(json!(["HOSTING_REQUEST"])).await;
    let receipt = json!({
        "operationId": "0190a000-0000-7000-8002-000000000005",
        "requestId": "0190a000-0000-7000-8002-000000000006",
        "applicationId": APPLICATION, "deviceId": DEVICE,
        "queuedAt": "2026-12-11T18:00:00Z", "source": "HANDOFF",
        "state": "DONE", "failure": null, "observedHealth": "HEALTHY"
    });
    hub.answer(
        "HostingApplyRecovery",
        data(json!({
            "hostingApplyRecovery": {"rows": [receipt], "nextCursor": null}
        })),
    );
    let command = hub
        .operator(API_KEY)
        .run(&format!(
            "containers applies {DEVICE} --recover --application {APPLICATION} \
             --state done --source handoff --json"
        ))
        .await;
    assert_eq!(command.succeeds().json()["rows"][0], receipt);

    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({"read": "allow"}));
    let mut session = desk.open(&hub, API_KEY, &["--read-only"]).await;
    let response = session
        .tool(
            TOOL,
            json!({
                "recover": true, "device": DEVICE, "application": APPLICATION,
                "state": "done", "source": "handoff",
            }),
        )
        .await;
    assert_eq!(response, command.json());
    session.end(API_KEY).await;
    assert_scoped_handoff_reads(&hub);
}

fn assert_scoped_handoff_reads(hub: &FakeHub) {
    let reads: Vec<_> = hub
        .seen()
        .into_iter()
        .filter(|call| call.operation == "HostingApplyRecovery")
        .collect();
    assert_eq!(reads.len(), 2);
    let bearer = format!("Bearer {API_KEY}");
    for call in reads {
        let input = &call.variables["input"];
        assert_eq!(input["deviceId"], DEVICE);
        assert_eq!(input["applicationId"], APPLICATION);
        assert_eq!(input["state"], "DONE");
        assert_eq!(input["source"], "HANDOFF");
        assert_eq!(call.authorization.as_deref(), Some(bearer.as_str()));
    }
}

#[tokio::test]
async fn h77_legacy_device_applies_keep_their_selection_and_shape() {
    let hub = hub().await;
    hub.answer(
        "ApplicationApplies",
        data(json!({ "applicationApplies": [] })),
    );
    let operator = hub.operator(LOGIN_TOKEN);
    let legacy = operator
        .run(&format!("containers applies {DEVICE} --json"))
        .await;
    assert_eq!(legacy.succeeds().json(), json!([]));
    assert_ne!(operator.run("containers applies --json").await.code, 0);

    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow" }));
    let mut session = desk.open(&hub, LOGIN_TOKEN, &[]).await;
    let ordinary = session.tool(TOOL, json!({ "device": DEVICE })).await;
    assert_eq!(ordinary, json!({ "applies": [] }));
    session
        .refused(TOOL, json!({ "device": DEVICE, "first": 2 }))
        .await;
    session.end(LOGIN_TOKEN).await;
    assert!(
        hub.seen()
            .iter()
            .all(|call| call.operation != "HostingApplyRecovery")
    );
}
