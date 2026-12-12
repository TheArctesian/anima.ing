use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data};
use crate::mcp::session::{API_KEY, Desk, hub};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000002";
const EXACT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OPERATION: &str = "ContainerVolumeRead";
const TOOL: &str = "anima_container_volume";

fn one(name: &str, count: Option<i32>, names: &[&str], consumers: &Value) -> Value {
    json!({
        "name": name, "driver": "local", "size": "232.9MB", "containerCount": count,
        "containers": names, "observedConsumers": consumers,
        "mountpoint": "/private/h105-canary", "mountDestination": "/private/h105-canary",
    })
}

fn seed(hub: &FakeHub) {
    hub.answer(
        OPERATION,
        data(json!({ "containerStorage": { "volumes": [
        one("data", Some(2), &["used"], &json!([{ "containerId": EXACT, "name": "used" }])),
        one("empty", Some(0), &[], &json!([])),
        one("unobserved", None, &[], &json!([])),
        one("changed", Some(0), &["changed"], &json!([{ "containerId": EXACT, "name": "changed" }])),
    ] } })),
    );
}

#[tokio::test]
async fn h105_cli_and_mcp_share_exact_ids_and_report_disagreeing_evidence() {
    let hub = hub().await;
    seed(&hub);
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "off" }));
    let (status, stdout, stderr) = desk
        .run(
            API_KEY,
            &[
                "containers",
                "volume",
                DEVICE,
                "data",
                "--json",
                "--hub",
                &hub.origin,
            ],
        )
        .await;
    assert_eq!(status, 0, "{stderr}");
    let expected = json!({ "volume": {
        "deviceId": DEVICE, "name": "data", "driver": "local", "size": "232.9MB",
        "containerCount": 2, "containers": ["used"],
        "observedConsumers": [{ "containerId": EXACT, "name": "used" }],
        "useState": "ATTACHED", "consumerEvidence": "PARTIAL",
    } });
    assert_eq!(serde_json::from_str::<Value>(&stdout).unwrap(), expected);
    let (mut mcp, _) = desk.start(&hub, API_KEY, &[]).await;
    let response = mcp
        .call(TOOL, json!({ "device": DEVICE, "volume": "data" }))
        .await;
    assert_eq!(response["structuredContent"], expected, "{response}");
    for (name, state, evidence) in [
        ("empty", "REPORTED_UNUSED", "MATCHES_COUNT"),
        ("unobserved", "UNKNOWN", "COUNT_UNAVAILABLE"),
        ("changed", "UNKNOWN", "DISCREPANCY"),
    ] {
        let response = mcp
            .call(TOOL, json!({ "device": DEVICE, "volume": name }))
            .await;
        let found = &response["structuredContent"]["volume"];
        assert_eq!(found["useState"], state, "{response}");
        assert_eq!(found["consumerEvidence"], evidence, "{response}");
        assert!(!response.to_string().contains("h105-canary"));
    }
    let gone = mcp
        .call(TOOL, json!({ "device": DEVICE, "volume": "dat" }))
        .await;
    assert_eq!(gone["structuredContent"], json!({ "volume": null }));
    mcp.finish().await;

    let reads: Vec<_> = hub
        .seen()
        .into_iter()
        .filter(|seen| !matches!(seen.operation.as_str(), "Me" | "KeyPermissions"))
        .collect();
    assert_eq!(reads.len(), 6);
    for read in reads {
        assert_eq!(read.operation, OPERATION);
        assert_eq!(read.variables, json!({ "deviceId": DEVICE }));
    }
}
