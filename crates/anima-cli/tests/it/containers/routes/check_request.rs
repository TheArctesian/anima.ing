use serde_json::{Value, json};

use super::{API_KEY, Desk, hub, run};
use crate::{
    kit::fake_hub::{FakeHub, data},
    mcp::session::hub_holding,
};

const CHECK: &str = "anima_route_check";
const STATUS: &str = "anima_route_check_status";
const ROUTE: &str = "0190a000-0000-7000-8005-000000000111";
const REQUEST: &str = "0190a000-0000-7000-8006-000000000111";

fn pending() -> Value {
    json!({
        "id": REQUEST, "revision": 1, "expiresAt": "2026-12-12T00:00:00Z",
        "state": "PENDING_REVIEW", "blocker": "OPERATOR_APPROVAL_REQUIRED",
        "reviewPath": format!("/hosting/routes/check/{REQUEST}"),
        "routeId": ROUTE, "name": "app.example.net", "kind": "WEB", "access": "PRIVATE",
        "deviceId": "machine-111", "applicationId": "application-111", "port": 3000,
        "listenPort": null, "protocol": null, "rule": "HUB_BOUND_TXT", "receipt": null,
    })
}

#[tokio::test]
async fn h111_cli_and_mcp_prepare_and_follow_the_same_exact_check() {
    let hub = hub_holding(json!(["HOSTING_ROUTE_REQUEST"])).await;
    hub.answer(
        "PrepareHostingRouteCheck",
        data(json!({ "prepareHostingRouteCheck": pending() })),
    );
    let mut complete = pending();
    complete["state"] = json!("CHECKED");
    complete["blocker"] = Value::Null;
    complete["receipt"] = json!({
        "routeId": ROUTE, "checkedAt": "2026-12-11T22:30:30Z",
        "observation": "NOT_VERIFIED", "proof": "WAITING", "failedReads": 1, "waitsFor": "PROOF",
    });
    hub.answer(
        "HostingRouteCheckStatus",
        data(json!({ "hostingRouteCheckRequest": complete })),
    );
    let draft = run(&hub, &["check", ROUTE, "--prepare", "--json"]).await;
    let receipt = run(&hub, &["check-status", REQUEST, "--json"]).await;
    assert_eq!(draft.code, 0, "{draft:?}");
    assert_eq!(receipt.code, 0, "{receipt:?}");

    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let prepared = session.call(CHECK, json!({ "id": ROUTE })).await;
    let completed = session.call(STATUS, json!({ "id": REQUEST })).await;
    assert_eq!(
        prepared["structuredContent"]["request"],
        draft.json(),
        "{prepared}"
    );
    assert_eq!(
        completed["structuredContent"]["request"],
        receipt.json(),
        "{completed}"
    );
    session.finish().await;
    assert_wire(&hub);
}

fn assert_wire(hub: &FakeHub) {
    let calls = hub.seen();
    let scoped: Vec<_> = calls
        .iter()
        .filter(|item| !matches!(item.operation.as_str(), "Me" | "KeyPermissions"))
        .collect();
    assert_eq!(scoped.len(), 4);
    for call in scoped {
        for protected in [
            "approveHostingRouteCheck",
            "checkApplicationRoute",
            "proofRecordValue",
            "redirectTo",
            "totpCode",
        ] {
            assert!(!call.query.contains(protected), "{protected}");
        }
        match call.operation.as_str() {
            "PrepareHostingRouteCheck" => assert_eq!(call.variables, json!({ "routeId": ROUTE })),
            "HostingRouteCheckStatus" => {
                assert!(!call.query.contains("mutation"));
                assert_eq!(call.variables, json!({ "id": REQUEST }));
            }
            unexpected => panic!("unexpected operation {unexpected}"),
        }
    }
}

#[tokio::test]
async fn h111_an_ordinary_write_key_cannot_discover_or_call_route_check_tools() {
    let hub = hub().await;
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let names = session.tool_names().await;
    for (tool, id) in [(CHECK, ROUTE), (STATUS, REQUEST)] {
        assert!(!names.iter().any(|name| name == tool));
        let denied = session.call(tool, json!({ "id": id })).await;
        assert!(
            denied["error"].is_object() || denied["isError"] == true,
            "{denied}"
        );
    }
    session.finish().await;
    assert!(
        hub.seen()
            .iter()
            .all(|item| matches!(item.operation.as_str(), "Me" | "KeyPermissions"))
    );
}

#[tokio::test]
async fn h111_refuses_a_reply_with_a_different_browser_review_path() {
    let hub = hub_holding(json!(["HOSTING_ROUTE_REQUEST"])).await;
    let mut wrong = pending();
    wrong["reviewPath"] = json!("/hosting/routes/check/0190a000-0000-7000-8006-000000000112");
    hub.answer(
        "PrepareHostingRouteCheck",
        data(json!({ "prepareHostingRouteCheck": wrong })),
    );
    let receipt = run(&hub, &["check", ROUTE, "--prepare"]).await;
    assert_ne!(receipt.code, 0, "{receipt:?}");
    assert_eq!(receipt.stdout, "", "{receipt:?}");
}

#[tokio::test]
async fn h111_human_receipt_shows_the_review_target_and_observation_count() {
    let hub = hub_holding(json!(["HOSTING_ROUTE_REQUEST"])).await;
    let mut complete = pending();
    complete["state"] = json!("CHECKED");
    complete["receipt"] = json!({
        "routeId": ROUTE, "checkedAt": "2026-12-11T22:30:30Z",
        "observation": "NOT_VERIFIED", "proof": "WAITING", "failedReads": 1, "waitsFor": "PROOF",
    });
    hub.answer(
        "HostingRouteCheckStatus",
        data(json!({ "hostingRouteCheckRequest": complete })),
    );
    let receipt = run(&hub, &["check-status", REQUEST]).await;
    assert_eq!(receipt.code, 0, "{receipt:?}");
    for word in [
        "Expires",
        "application-111",
        "machine-111",
        "3000",
        "HUB_BOUND_TXT",
    ] {
        assert!(receipt.stdout.contains(word), "{receipt:?}");
    }
    assert!(
        receipt.stdout.lines().any(|line| {
            line.contains("Consecutive unsuccessful checks") && line.trim_end().ends_with(" 1")
        }),
        "{receipt:?}"
    );
}
