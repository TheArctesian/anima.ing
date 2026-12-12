use serde_json::{Value, json};

use crate::kit::{
    Anima,
    fake_hub::{FakeHub, data},
};
use crate::mcp::session::{API_KEY, Desk, LOGIN_TOKEN, hub, hub_holding};

use super::{DEVICE, structured};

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
    let run = Anima::new()
        .with("ANIMA_TOKEN", LOGIN_TOKEN)
        .run(&[
            "containers",
            "applies",
            DEVICE,
            "--recover",
            "--application",
            APPLICATION,
            "--state",
            "failed",
            "--source",
            "direct",
            "--first",
            "1",
            "--hub",
            &hub.origin,
            "--json",
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.json()["nextCursor"], "sealed-cursor");

    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow" }));
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let mut filter = json!({
        "recover": true, "device": DEVICE, "application": APPLICATION,
        "state": "failed", "source": "direct", "first": 1,
    });
    let first = session.call(TOOL, filter.clone()).await;
    assert_eq!(structured(&first), &run.json());
    filter["after"] = json!("sealed-cursor");
    let following = session.call(TOOL, filter).await;
    assert!(structured(&following).get("nextCursor").is_none());
    session.finish().await;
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
    let command = Anima::new()
        .with("ANIMA_TOKEN", API_KEY)
        .run(&[
            "containers",
            "applies",
            DEVICE,
            "--recover",
            "--application",
            APPLICATION,
            "--state",
            "done",
            "--source",
            "handoff",
            "--hub",
            &hub.origin,
            "--json",
        ])
        .await;
    assert_eq!(command.code, 0, "{command:?}");
    assert_eq!(command.json()["rows"][0], receipt);

    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({"read": "allow"}));
    let (mut session, _) = desk.start(&hub, API_KEY, &["--read-only"]).await;
    let response = session
        .call(
            TOOL,
            json!({
                "recover": true, "device": DEVICE, "application": APPLICATION,
                "state": "done", "source": "handoff",
            }),
        )
        .await;
    assert_eq!(structured(&response), &command.json());
    session.finish().await;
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
    let anima = Anima::new().with("ANIMA_TOKEN", LOGIN_TOKEN);
    let legacy = anima
        .run(&[
            "containers",
            "applies",
            DEVICE,
            "--hub",
            &hub.origin,
            "--json",
        ])
        .await;
    assert_eq!(legacy.code, 0, "{legacy:?}");
    assert_eq!(legacy.json(), json!([]));
    let missing = anima
        .run(&["containers", "applies", "--hub", &hub.origin, "--json"])
        .await;
    assert_ne!(missing.code, 0);

    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow" }));
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let ordinary = session.call(TOOL, json!({ "device": DEVICE })).await;
    assert_eq!(structured(&ordinary), &json!({ "applies": [] }));
    let rejected = session
        .call(TOOL, json!({ "device": DEVICE, "first": 2 }))
        .await;
    assert_eq!(rejected["isError"], true);
    session.finish().await;
    assert!(
        hub.seen()
            .iter()
            .all(|call| call.operation != "HostingApplyRecovery")
    );
}
