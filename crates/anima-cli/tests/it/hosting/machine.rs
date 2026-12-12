//! H70. Compare the real CLI and MCP against the same scoped workload observations.

use serde_json::{Value, json};

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data, refusal};
use crate::mcp::session::{API_KEY, Desk, hub};

const TOOL: &str = "anima_hosting_machine";
const DEVICE: &str = "77232373-f444-4986-a928-5911005d1cb0";
const PEER: &str = "72c2d698-8f24-45d2-afb5-9baa7e77cc0e";
const APPLICATION: &str = "2cc2464c-6288-454f-97e2-22da327e23bd";

fn seed(hub: &FakeHub) {
    hub.answer(
        "HostingMachineIdentity",
        data(json!({"device": {"id": DEVICE, "name": "larch", "status": "UP"}})),
    );
    hub.answer_device(
        "ApplicationInventory",
        DEVICE,
        data(json!({"containers": [
            {"id": "cafe00000111", "name": "larch-web", "state": "RUNNING", "health": "HEALTHY",
             "managedApplicationId": APPLICATION, "composeProject": "house", "composeProjectState": null},
            {"id": "cafe00000112", "name": "larch-worker", "state": "RUNNING", "health": "HEALTHY",
             "managedApplicationId": APPLICATION, "composeProject": "house", "composeProjectState": null},
        ]})),
    );
    hub.answer(
        "HostingMachineModels",
        data(json!({"modelCopies": [
            {"id": "here-copy", "address": "fern:q4", "state": "DOWNLOADED", "place": {"id": DEVICE}},
            {"id": "peer-copy", "address": "fern:q4", "state": "DOWNLOADED", "place": {"id": PEER}},
        ]})),
    );
    hub.answer_device(
        "HostingMachineStorage",
        DEVICE,
        refusal(
            "FORBIDDEN",
            "Protected data from an upstream storage refusal",
        ),
    );
    hub.answer(
        "HostingMachineRoutes",
        data(json!({"applicationRoutes": [
            {"id": "here-route", "name": "app.example.test", "kind": "WEB", "access": "PUBLIC",
             "applicationId": APPLICATION, "deviceId": DEVICE, "waitsFor": null},
            {"id": "peer-route", "name": "peer.example.test", "kind": "WEB", "access": "PRIVATE",
             "applicationId": APPLICATION, "deviceId": PEER, "waitsFor": null},
        ]})),
    );
}

#[tokio::test]
async fn h70_machine_pins_workload_identity_and_preserves_refusal_on_both_surfaces() {
    let hub = hub().await;
    seed(&hub);
    let cli = Anima::new()
        .with("ANIMA_TOKEN", API_KEY)
        .run(&["hosting", "machine", DEVICE, "--json", "--hub", &hub.origin])
        .await;
    assert_eq!(cli.code, 0, "{cli:?}");
    let view = cli.json();
    assert_eq!(view["device"]["id"], DEVICE);
    assert_eq!(view["applications"]["value"]["total"], 1);
    let application = &view["applications"]["value"]["rows"][0];
    assert_eq!(application["selectionId"], APPLICATION);
    assert_eq!(application["containerCount"], 2);
    assert_eq!(view["models"]["value"]["total"], 1);
    assert_eq!(view["models"]["value"]["rows"][0]["id"], "here-copy");
    assert_eq!(view["routes"]["value"]["total"], 1);
    assert_eq!(view["routes"]["value"]["rows"][0]["id"], "here-route");
    assert_eq!(
        view["storage"],
        json!({"state": "unavailable", "code": "FORBIDDEN"})
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    assert!(session.tool_names().await.iter().any(|name| name == TOOL));
    let mcp = session.call(TOOL, json!({"device": DEVICE})).await;
    assert_eq!(mcp["isError"], false, "{mcp}");
    assert_eq!(mcp["structuredContent"], view);
    session.finish().await;

    let seen = hub.seen();
    for read in &seen {
        match read.operation.as_str() {
            "ApplicationInventory" | "HostingMachineStorage" => {
                assert_eq!(read.variables["deviceId"], DEVICE);
            }
            "HostingMachineIdentity" => assert_eq!(read.variables["id"], DEVICE),
            "HostingMachineRoutes" => assert!(!read.query.contains("proofRecordValue")),
            "HostingMachineModels" => assert!(!read.query.contains("repository")),
            _ => {}
        }
    }
    assert!(!view.to_string().contains("peer-"));
}

#[tokio::test]
async fn h70_machine_requires_exact_identity_before_reading_any_workloads() {
    let hub = hub().await;
    hub.answer(
        "HostingMachineIdentity",
        data(json!({"device": {"id": PEER, "name": "birch", "status": "UP"}})),
    );
    let cli = Anima::new()
        .with("ANIMA_TOKEN", API_KEY)
        .run(&["hosting", "machine", DEVICE, "--json", "--hub", &hub.origin])
        .await;
    assert_eq!(cli.code, 3, "{cli:?}");
    assert_eq!(
        hub.seen()
            .iter()
            .map(|seen| seen.operation.as_str())
            .collect::<Vec<_>>(),
        ["HostingMachineIdentity"]
    );
}

#[tokio::test]
async fn h70_machine_preserves_device_scoped_volume_name_and_missing_usage() {
    let hub = hub().await;
    seed(&hub);
    hub.answer_device("HostingMachineStorage", DEVICE, data(json!({"containerStorage": {
        "volumes": [{"name": "atlas-data", "driver": "local", "size": "48 MB", "containerCount": null}],
        "usage": [{"type": "Build Cache", "size": "N/A", "totalCount": 0, "activeCount": 0, "reclaimable": ""}],
    }})));
    let cli = Anima::new()
        .with("ANIMA_TOKEN", API_KEY)
        .run(&["hosting", "machine", DEVICE, "--json", "--hub", &hub.origin])
        .await;
    assert_eq!(cli.code, 0, "{cli:?}");
    let storage: Value = cli.json()["storage"].clone();
    assert_eq!(storage["state"], "observed");
    let volumes = &storage["value"]["volumes"];
    assert_eq!(volumes["total"], 1);
    assert_eq!(volumes["rows"][0]["name"], "atlas-data");
    assert_eq!(volumes["rows"][0]["containerCount"], Value::Null);
    let usage = &storage["value"]["usage"];
    assert_eq!(usage.as_array().expect("usage rows").len(), 1);
    assert_eq!(usage[0]["type"], "Build Cache");
    assert_eq!(usage[0]["size"], Value::Null);
    assert_eq!(usage[0]["reclaimable"], Value::Null);
}
