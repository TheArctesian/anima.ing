use serde_json::{Value, json};

use crate::{
    kit::{
        Anima,
        fake_hub::{FakeHub, data},
    },
    mcp::session::{API_KEY, Desk, hub, hub_holding},
};

const ADD: &str = "anima_route_add";
const STATUS: &str = "anima_route_request_status";
const REQUEST: &str = "0190a000-0000-7000-8002-000000000021";
const APP: &str = "0190a000-0000-7000-8009-000000000001";
const DEVICE: &str = "0190a000-0000-7000-8002-000000000002";

fn prepare_arguments() -> Value {
    json!({
        "name": "photos.example.com", "applicationId": APP, "deviceId": DEVICE, "publishedPort": 3000
    })
}

fn receipt() -> Value {
    json!({
        "id": REQUEST, "revision": 1, "state": "PENDING_REVIEW", "blocker": "OPERATOR_APPROVAL_REQUIRED",
        "name": "photos.example.com", "applicationId": APP, "deviceId": DEVICE, "publishedPort": 3000,
        "access": "PRIVATE", "deviceName": "atlas", "sameSiteAsHub": false,
        "expiresAt": "2026-12-12T00:00:00Z", "routeId": null, "waitsFor": null,
        "reviewPath": format!("/hosting/routes/requests/{REQUEST}"),
    })
}

fn seed(hub: &FakeHub) {
    hub.answer(
        "PrepareHostingRouteRequest",
        data(json!({ "prepareHostingRouteRequest": receipt() })),
    );
    let mut registered = receipt();
    registered["state"] = json!("REGISTERED");
    registered["blocker"] = Value::Null;
    registered["routeId"] = json!("one-route");
    registered["waitsFor"] = json!("PROOF");
    hub.answer(
        "HostingRouteRequestStatus",
        data(json!({ "hostingRouteRequest": registered })),
    );
}

#[tokio::test]
async fn h109_cli_and_mcp_return_the_same_scoped_request_and_pending_route() {
    let hub = hub_holding(json!(["HOSTING_ROUTE_REQUEST"])).await;
    seed(&hub);
    let cli = Anima::new().with("ANIMA_TOKEN", API_KEY);
    let proposal = cli
        .run(&[
            "route",
            "add",
            "photos.example.com",
            "--prepare",
            "--application",
            APP,
            "--device",
            DEVICE,
            "--port",
            "3000",
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(proposal.code, 0, "{proposal:?}");
    let status = cli
        .run(&[
            "route",
            "request-status",
            REQUEST,
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(status.code, 0, "{status:?}");
    assert_eq!(status.json()["waitsFor"], "PROOF");

    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let names = session.tool_names().await;
    assert!(names.iter().any(|name| name == ADD));
    assert!(names.iter().any(|name| name == STATUS));
    let answer = session.call(ADD, prepare_arguments()).await;
    assert_eq!(
        answer["structuredContent"]["request"],
        proposal.json(),
        "{answer}"
    );
    let answer = session.call(STATUS, json!({ "id": REQUEST })).await;
    assert_eq!(
        answer["structuredContent"]["request"],
        status.json(),
        "{answer}"
    );
    session.finish().await;
    assert_exact_proposals(&hub);
}

fn assert_exact_proposals(hub: &FakeHub) {
    let seen = hub.seen();
    let proposals: Vec<_> = seen
        .iter()
        .filter(|call| call.operation == "PrepareHostingRouteRequest")
        .collect();
    assert_eq!(proposals.len(), 2);
    for call in proposals {
        let mut expected = prepare_arguments();
        expected["access"] = json!("PRIVATE");
        assert_eq!(call.variables, json!({ "input": expected }));
        assert!(!call.query.contains("proofRecordValue"));
    }
    assert!(seen.iter().all(|call| {
        !call.query.contains("approveHostingRouteRequest")
            && !call.query.contains("addApplicationRoute")
    }));
}

#[tokio::test]
async fn h109_ordinary_keys_and_public_prepare_cannot_submit_a_route() {
    let hub = hub().await;
    let cli = Anima::new().with("ANIMA_TOKEN", API_KEY);
    let outcome = cli
        .run(&[
            "route",
            "add",
            "photos.example.com",
            "--prepare",
            "--application",
            APP,
            "--device",
            DEVICE,
            "--port",
            "3000",
            "--access",
            "public",
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(hub.seen().is_empty());

    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let names = session.tool_names().await;
    assert!(names.iter().any(|name| name == "anima_route_get"));
    for name in [ADD, STATUS] {
        assert!(!names.iter().any(|tool| tool == name));
    }
    let before = hub.seen().len();
    assert_eq!(
        session.call(ADD, prepare_arguments()).await["isError"],
        true
    );
    assert_eq!(hub.seen().len(), before);
    session.finish().await;
}
