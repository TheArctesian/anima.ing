use serde_json::{Value, json};

use crate::{
    kit::fake_hub::data,
    mcp::session::{API_KEY, Desk, hub, hub_holding},
};

const CONNECTION: &str = "193f1cef-4f9e-4dbf-9f3a-698c57d8a92b";
const TOOL: &str = "anima_domain_plan";

#[tokio::test]
async fn h117_cli_and_mcp_return_the_same_typed_manual_preview() {
    let hub = hub_holding(json!(["HOSTING_DOMAIN_REQUEST"])).await;
    let preview = json!({
        "connectionId": CONNECTION, "zone": "example.test", "ingressRevision": 2,
        "digest": "b".repeat(64), "state": "DESIRED_RECORD", "action": "PREVIEW_ONLY",
        "desired": { "owner": "*.example.test", "kind": "A", "value": "8.8.8.8", "ttlSeconds": null },
        "evidence": {
            "ownership": "PENDING", "wildcard": "UNKNOWN", "apex": "UNKNOWN", "explicitRecords": "UNKNOWN",
            "delegation": "UNKNOWN", "originReachability": "UNKNOWN", "certificateCoverage": "UNKNOWN", "serving": "UNKNOWN",
        },
    });
    hub.answer(
        "DomainWildcardPreview",
        data(json!({ "hostingDomainWildcardPreview": preview })),
    );
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "off" }));
    let args = [
        "domain",
        "plan",
        CONNECTION,
        "--expected-ingress-revision",
        "2",
        "--json",
        "--hub",
        &hub.origin,
    ];
    let (code, stdout, stderr) = desk.run(API_KEY, &args).await;
    assert_eq!(code, 0, "{stderr}");
    let (mut mcp, _) = desk.start(&hub, API_KEY, &[]).await;
    let preview = json!({ "preview": preview });
    let reply = mcp
        .call(
            TOOL,
            json!({ "connection": CONNECTION, "expectedIngressRevision": 2 }),
        )
        .await;
    assert_eq!(reply["isError"], false, "{reply}");
    assert_eq!(reply["structuredContent"], preview);
    assert_eq!(serde_json::from_str::<Value>(&stdout).unwrap(), preview);
    mcp.finish().await;
    let reads: Vec<_> = hub
        .seen()
        .into_iter()
        .filter(|call| call.operation == "DomainWildcardPreview")
        .collect();
    assert_eq!(reads.len(), 2);
    assert!(reads.iter().all(|call| call.query.starts_with("query")
        && call.variables == json!({ "connection": CONNECTION, "revision": 2 })));
}

#[tokio::test]
async fn h117_unpermitted_key_cannot_discover_or_call_the_preview() {
    let hub = hub().await;
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "off" }));
    let (mut mcp, _) = desk.start(&hub, API_KEY, &[]).await;
    assert!(!mcp.tool_names().await.iter().any(|name| name == TOOL));
    let refused = mcp
        .call(
            TOOL,
            json!({ "connection": CONNECTION, "expectedIngressRevision": 2 }),
        )
        .await;
    assert_eq!(refused["isError"], true);
    mcp.finish().await;
    assert!(
        hub.seen()
            .iter()
            .all(|call| call.operation != "DomainWildcardPreview")
    );
}
