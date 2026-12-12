use serde_json::{Value, json};

use crate::kit::{Anima, fake_hub::data};
use crate::mcp::session::{Desk, LOGIN_TOKEN, hub};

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
