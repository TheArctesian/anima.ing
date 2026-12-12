use serde_json::{Value, json};

use crate::{
    kit::fake_hub::{FakeHub, data},
    mcp::session::{API_KEY, Desk, hub_holding},
};

const CONNECTION: &str = "193f1cef-4f9e-4dbf-9f3a-698c57d8a92b";
const REQUEST: &str = "7b764a2e-acd7-4cf1-bd6b-b94be3923420";

fn proposal() -> Value {
    json!({
        "id": REQUEST, "connectionId": CONNECTION, "zone": "example.test", "mode": "MANUAL_DNS",
        "state": "PENDING_REVIEW", "record": { "kind": "A", "value": "8.8.8.8" },
        "digest": "1".repeat(64), "expectedRevision": null, "revision": null,
        "reviewPath": format!("/hosting/routes/domain/{CONNECTION}/ingress/{REQUEST}"),
        "expiresAt": "2030-05-05T12:30:00Z", "selectedAt": null, "configurationMatches": true,
        "guidanceState": "PROPOSED",
    })
}

fn ingress_answers(hub: &FakeHub) -> (Value, Value) {
    let proposal = proposal();
    let mut historical = proposal.clone();
    historical["state"] = json!("SELECTED");
    historical["configurationMatches"] = json!(false);
    historical["guidanceState"] = json!("PREVIOUS");
    historical["revision"] = json!(1);
    let inspection = json!({
        "connectionId": CONNECTION, "zone": "example.test", "current": historical, "proposal": proposal,
        "modes": [
            { "mode": "MANUAL_DNS", "available": true, "reason": null },
            { "mode": "PUBLIC_ORIGIN", "available": false, "reason": "PUBLIC_PROBE_REVIEW_REQUIRED" },
            { "mode": "CLOUDFLARE_TUNNEL", "available": false, "reason": "PROVIDER_SCOPE_REVIEW_REQUIRED" }
        ],
        "dnsProof": "PENDING", "originReachability": "UNKNOWN", "certificate": "UNKNOWN", "serving": "UNKNOWN",
    });
    hub.answer(
        "DomainIngressPrepare",
        data(json!({ "prepareHostingDomainIngress": proposal })),
    );
    hub.answer(
        "DomainIngressInspect",
        data(json!({ "hostingDomainIngress": inspection })),
    );
    (proposal, inspection)
}

#[tokio::test]
async fn h116_guidance_and_pending_observations_are_identical_through_cli_and_mcp() {
    let hub = hub_holding(json!(["HOSTING_DOMAIN_REQUEST"])).await;
    let (proposal, inspection) = ingress_answers(&hub);
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut mcp, _) = desk.start(&hub, API_KEY, &[]).await;
    for (args, tool, input, expected) in [
        (
            vec!["ingress", CONNECTION, "--mode", "manual-dns"],
            "anima_domain_ingress",
            json!({ "connection": CONNECTION, "mode": "manual-dns" }),
            json!({ "proposal": proposal }),
        ),
        (
            vec!["inspect", CONNECTION, "--request", REQUEST],
            "anima_domain_inspect",
            json!({ "connection": CONNECTION, "request": REQUEST }),
            json!({ "ingress": inspection }),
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
    let prepared: Vec<_> = seen
        .iter()
        .filter(|call| call.operation == "DomainIngressPrepare")
        .collect();
    assert_eq!(prepared.len(), 2);
    assert!(
        prepared
            .iter()
            .all(|call| call.variables["input"]["connectionId"] == CONNECTION)
    );
    assert!(
        seen.iter()
            .all(|call| !call.query.contains("selectHostingDomainIngress"))
    );
}
