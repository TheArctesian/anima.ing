use serde_json::{Value, json};

use crate::mcp::session::{API_KEY, Desk, hub_holding};

use super::{APP, DEVICE, REQUEST, ROUTE, data, pending, request};

const PREPARE: &str = "anima_route_remove";
const STATUS: &str = "anima_route_remove_status";

fn target() -> Value {
    json!({
        "routeId": ROUTE, "expectedName": "photos.example.net", "applicationId": APP, "deviceId": DEVICE,
    })
}

#[tokio::test]
async fn h113_mcp_listing_requires_the_exact_grant_and_off_blocks_only_preparation() {
    for permission in ["HOSTING_ROUTE_REQUEST", "HOSTING_ROUTE_REMOVAL_REQUEST"] {
        let hub = hub_holding(json!([permission])).await;
        let desk = Desk::new();
        let own_grant = permission == "HOSTING_ROUTE_REMOVAL_REQUEST";
        desk.save_permissions(
            &hub.origin,
            &json!({ "change": if own_grant { "off" } else { "allow" }, "read": "allow" }),
        );
        let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
        let tools = session.tool_names().await;
        assert!(!tools.iter().any(|name| name == PREPARE));
        assert_eq!(tools.iter().any(|name| name == STATUS), own_grant);
        let sent = hub.seen().len();
        assert_eq!(session.call(PREPARE, target()).await["isError"], true);
        assert_eq!(hub.seen().len(), sent);
        session.finish().await;
    }
}

#[tokio::test]
async fn h113_mcp_ask_prepares_without_approval_authority_and_matches_cli_status() {
    let hub = hub_holding(json!(["HOSTING_ROUTE_REMOVAL_REQUEST"])).await;
    hub.answer(
        "PrepareHostingRouteRemoval",
        data(json!({ "prepareHostingRouteRemoval": pending() })),
    );
    let mut finished = pending();
    finished["state"] = json!("REMOVED");
    finished["blocker"] = Value::Null;
    finished["receipt"] = json!({ "routeId": ROUTE, "removedAt": "2026-12-11T00:01:00Z" });
    hub.answer(
        "HostingRouteRemovalStatus",
        data(json!({ "hostingRouteRemovalRequest": finished })),
    );

    let cli = request(&hub, &["--status", REQUEST]).await;
    assert_eq!(cli.code, 0, "{cli:?}");
    let desk = Desk::asking();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "ask" }));
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    session.approval = Some(json!({ "action": "decline" }));
    let denied = session.call(PREPARE, target()).await;
    assert_eq!(denied["isError"], true);
    assert_eq!(session.asked.len(), 1);
    assert!(
        !hub.seen()
            .iter()
            .any(|operation| operation.operation == "PrepareHostingRouteRemoval")
    );

    session.approval = Some(json!({ "action": "accept", "content": { "approve": true } }));
    let prepared = session.call(PREPARE, target()).await;
    assert_eq!(prepared["structuredContent"]["request"], pending());
    let mut forbidden = target();
    forbidden["totpCode"] = json!("111111");
    assert_eq!(session.call(PREPARE, forbidden).await["isError"], true);
    let watched = session
        .call(STATUS, json!({ "id": REQUEST, "watch": true }))
        .await;
    assert_eq!(
        watched["structuredContent"],
        json!({ "request": cli.json(), "terminal": true, "checks": 1 })
    );
    session.finish().await;
    let sent = hub.seen();
    let staged: Vec<_> = sent
        .iter()
        .filter(|operation| operation.operation == "PrepareHostingRouteRemoval")
        .collect();
    assert_eq!(staged.len(), 1);
    assert_eq!(staged[0].variables["input"], target());
    assert!(sent.iter().all(|operation| {
        !operation.query.contains("approveHostingRouteRemoval")
            && !operation.query.contains("removeApplicationRoute")
    }));
}
