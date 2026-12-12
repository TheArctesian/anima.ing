use serde_json::{Value, json};

use crate::kit::fake_hub::data;
use crate::mcp::session::{API_KEY, Desk, hub};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000002";
const READ: &str = "ContainerStorageRead";
const PREVIEW: &str = "anima_container_prune_plan";

async fn cli_preview(desk: &Desk, origin: &str) -> Value {
    let (status, stdout, stderr) = desk
        .run(
            API_KEY,
            &[
                "containers",
                "prune-plan",
                DEVICE,
                "--class",
                "images",
                "--class",
                "networks",
                "--class",
                "containers",
                "--json",
                "--hub",
                origin,
            ],
        )
        .await;
    assert_eq!(status, 0, "{stderr}");
    serde_json::from_str(&stdout).unwrap()
}

#[tokio::test]
async fn h106_cli_and_mcp_preview_selected_scope_without_queueing_cleanup() {
    let hub = hub().await;
    hub.answer(READ, data(json!({ "containerStorage": {
        "images": [], "volumes": [], "usage": [
            { "type": "Containers", "totalCount": 7, "activeCount": 5, "size": "68MB", "reclaimable": "N/A" },
            { "type": "Images", "totalCount": 6, "activeCount": 6, "size": "200MB", "reclaimable": "0B (0%)" },
            { "type": "Local Volumes", "totalCount": 3, "activeCount": 1, "size": "80GB", "reclaimable": "60GB (75%)" },
        ],
    } })));
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "off" }));
    let cli = cli_preview(&desk, &hub.origin).await;
    let observed = json!({ "preview": {
        "deviceId": DEVICE,
        "classes": [
            { "class": "IMAGES", "dockerReclaimable": "0B (0%)" },
            { "class": "NETWORKS", "dockerReclaimable": null },
            { "class": "CONTAINERS", "dockerReclaimable": null },
        ],
        "estimateScope": "DOCKER_ENGINE",
        "eligibility": "UNOBSERVED",
        "exclusions": ["VOLUMES", "PROTECTED_RESOURCES", "ADOPTED_CONTAINERS_AND_NETWORKS", "KEPT_IMAGES"],
    } });
    assert_eq!(cli, observed);

    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let reply = session
        .call(
            PREVIEW,
            json!({ "device": DEVICE, "classes": ["IMAGES", "NETWORKS", "CONTAINERS"] }),
        )
        .await;
    assert_eq!(reply["structuredContent"], observed, "{reply}");
    for classes in [json!([]), json!(["IMAGES", "IMAGES"]), json!(["VOLUMES"])] {
        let rejected = session
            .call(PREVIEW, json!({ "device": DEVICE, "classes": classes }))
            .await;
        assert_eq!(rejected["isError"], true, "{rejected}");
    }
    let names = session.tool_names().await;
    for blocked in ["anima_container_prune", "anima_container_prune_status"] {
        assert!(names.iter().all(|name| name != blocked));
        let refused = session.call(blocked, json!({ "device": DEVICE })).await;
        assert_eq!(refused["isError"], true, "{refused}");
    }
    session.finish().await;
    let reads: Vec<_> = hub
        .seen()
        .into_iter()
        .filter(|seen| !matches!(seen.operation.as_str(), "Me" | "KeyPermissions"))
        .collect();
    assert_eq!(reads.len(), 2);
    for read in reads {
        assert_eq!(read.operation, READ);
        assert_eq!(read.variables, json!({ "deviceId": DEVICE }));
    }
}
