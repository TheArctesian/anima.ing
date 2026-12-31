mod dns;
mod ingress;
mod wildcard;

use serde_json::{Value, json};

use crate::{
    kit::fake_hub::{FakeHub, data},
    mcp::session::{API_KEY, Desk, hub, hub_holding},
};

const ID: &str = "193f1cef-4f9e-4dbf-9f3a-698c57d8a92b";

fn domain_answers(hub: &FakeHub) -> (Value, Value) {
    let prepared = json!({
        "id": ID, "provider": "MANUAL", "proposedZone": "example.test", "zone": null,
        "state": "PENDING_REVIEW", "expiresAt": "2030-05-05T12:30:00Z",
        "reviewPath": format!("/hosting/routes/domain/{ID}"),
        "account": null, "capabilities": [], "selectedAt": null, "lastVerifiedAt": null,
        "credentialExpiresAt": null, "reconnectReason": null
    });
    let mut selected = prepared.clone();
    selected["zone"] = json!("example.test");
    selected["state"] = json!("PENDING_DNS_PROOF");
    selected["selectedAt"] = json!("2030-05-05T12:01:00Z");
    hub.answer(
        "DomainConnect",
        data(json!({ "prepareHostingDomainConnection": prepared })),
    );
    hub.answer(
        "DomainZones",
        data(json!({ "hostingDomainZones": [selected] })),
    );
    hub.answer(
        "DomainStatus",
        data(json!({ "hostingDomainStatus": selected })),
    );

    (prepared, selected)
}

#[tokio::test]
async fn h115_manual_domain_results_match_through_cli_and_permitted_mcp() {
    let hub = hub_holding(json!(["HOSTING_DOMAIN_REQUEST"])).await;
    let (prepared, selected) = domain_answers(&hub);

    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut mcp, _) = desk.start(&hub, API_KEY, &[]).await;
    for (args, tool, input, expected) in [
        (
            vec!["connect", "--zone", "example.test"],
            "anima_domain_connect",
            json!({ "zone": "example.test" }),
            json!({ "connection": prepared }),
        ),
        (
            vec!["zones"],
            "anima_domain_zones",
            json!({}),
            json!({ "zones": [selected] }),
        ),
        (
            vec!["status", ID],
            "anima_domain_status",
            json!({ "id": ID }),
            json!({ "connection": selected }),
        ),
    ] {
        let mut words = vec!["domain"];
        words.extend(args);
        words.extend(["--json", "--hub", &hub.origin]);
        let (code, stdout, stderr) = desk.run(API_KEY, &words).await;
        assert_eq!(code, 0, "{stderr}");
        assert_eq!(serde_json::from_str::<Value>(&stdout).unwrap(), expected);
        let result = mcp.call(tool, input).await;
        assert_eq!(result["isError"], false, "{result}");
        assert_eq!(result["structuredContent"], expected);
    }
    mcp.finish().await;
    let seen = hub.seen();
    let writes: Vec<_> = seen
        .iter()
        .filter(|call| call.operation == "DomainConnect")
        .collect();
    assert_eq!(writes.len(), 2);
    assert!(
        writes.iter().all(|call| call.variables["input"]
            == json!({ "provider": "MANUAL", "zone": "example.test" }))
    );
    assert!(
        seen.iter()
            .all(|call| !call.query.contains("selectHostingDomainZone"))
    );
}

#[tokio::test]
async fn h115_keys_without_permission_cannot_discover_or_call_domain_tools() {
    let hub = hub().await;
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut mcp, _) = desk.start(&hub, API_KEY, &[]).await;
    let names = mcp.tool_names().await;
    for tool in [
        "anima_domain_connect",
        "anima_domain_zones",
        "anima_domain_status",
    ] {
        assert!(!names.iter().any(|name| name == tool));
        assert_eq!(mcp.call(tool, json!({})).await["isError"], true);
    }
    mcp.finish().await;
    assert!(
        hub.seen()
            .iter()
            .all(|call| !call.operation.starts_with("Domain"))
    );
}
