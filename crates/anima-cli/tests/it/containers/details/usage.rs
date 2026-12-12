//! H104 combines the Docker report without adding rounded image sizes.

use serde_json::{Value, json};

use super::{API_KEY, DEVICE, Desk, anima, assert_protocol_only, data, hub, storage};

async fn report(answer: Value) -> Value {
    let hub = hub().await;
    hub.answer("ContainerStorageRead", data(answer));
    let cli = anima(&hub, &["containers", "storage", DEVICE, "--json"]).await;
    assert_eq!(cli.code, 0, "{cli:?}");
    let observed = cli.json();
    let desk = Desk::new();
    let (mut mcp, _) = desk.start(&hub, API_KEY, &[]).await;
    let result = mcp
        .call("anima_container_storage", json!({ "device": DEVICE }))
        .await;
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(result["structuredContent"], observed);
    let (printed, stderr) = mcp.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
    observed
}

#[tokio::test]
async fn h104_an_empty_docker_inventory_keeps_observed_zero_and_missing_categories_distinct() {
    let observed = report(json!({ "containerStorage": {
        "images": [], "volumes": [],
        "usage": [
            { "type": "Images", "totalCount": 0, "activeCount": 0, "size": "0B", "reclaimable": "0B" },
            { "type": "Containers", "totalCount": 0, "activeCount": 0, "size": "0B", "reclaimable": "0B" },
            { "type": "Local Volumes", "totalCount": 0, "activeCount": 0, "size": "N/A", "reclaimable": "" }
        ]
    }})).await;
    let usage = &observed["usageByType"];
    assert_eq!(observed["images"], json!([]));
    assert_eq!(observed["volumes"], json!([]));
    assert_eq!(usage["images"]["totalCount"], 0);
    assert_eq!(usage["images"]["size"], "0B");
    assert_eq!(usage["containers"]["reclaimable"], "0B");
    assert_eq!(usage["localVolumes"].get("size"), Some(&Value::Null));
    assert_eq!(usage["localVolumes"].get("reclaimable"), Some(&Value::Null));
    assert_eq!(usage.get("buildCache"), Some(&Value::Null));
}

#[tokio::test]
async fn h104_shared_image_layers_use_the_engine_total_and_original_units() {
    let mut answer = storage();
    let storage = &mut answer["containerStorage"];
    storage["images"][1]["size"] = json!("435MB");
    storage["images"][1]["sharedSize"] = json!("420.8MB");
    storage["images"][1]["uniqueSize"] = json!("14.2MB");
    storage["usage"][0]["size"] = json!("484.5MB");
    storage["usage"][0]["reclaimable"] = json!("14.2MB (2%)");
    storage["usage"].as_array_mut().expect("usage").push(json!({
        "type": "Additional category", "totalCount": 1, "activeCount": 1,
        "size": "1.4kB", "reclaimable": "0B"
    }));
    let observed = report(answer).await;
    assert_eq!(observed["usageByType"]["images"]["size"], "484.5MB");
    assert_eq!(
        observed["usageByType"]["images"]["reclaimable"],
        "14.2MB (2%)"
    );
    assert_eq!(observed["images"][0]["sharedSize"], "420.8MB");
    assert_eq!(observed["images"][1]["sharedSize"], "420.8MB");
    assert_eq!(observed["images"][1]["uniqueSize"], "14.2MB");
    assert_eq!(observed["usage"][2]["type"], "Additional category");
    assert_eq!(observed["usage"][2]["size"], "1.4kB");
}
