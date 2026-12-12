//! H113: the existing direct path reviews one route and confirms it with a fresh read.

mod mcp;

use serde_json::{Value, json};

use super::fixture;
use crate::kit::{
    Anima, Outcome,
    fake_hub::{FakeHub, data},
};
use crate::mcp::session::{LOGIN_TOKEN, hub};

async fn remove(hub: &FakeHub, id: &str, choice: &str) -> Outcome {
    Anima::new()
        .with("ANIMA_TOKEN", LOGIN_TOKEN)
        .run(&[
            "route",
            "remove",
            id,
            choice,
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await
}

#[tokio::test]
async fn h113_direct_removal_confirms_then_verifies_the_same_id() {
    let case = fixture();
    let target = &case["routes"][0];
    let id = target["id"].as_str().expect("route id");
    let hub = hub().await;
    hub.answer(
        "RouteRemovalTarget",
        data(json!({ "applicationRoute": target })),
    );
    let unconfirmed = remove(&hub, id, "--no-input").await;
    assert_eq!(unconfirmed.code, 2, "{unconfirmed:?}");
    assert!(
        hub.seen()
            .iter()
            .all(|request| request.operation == "RouteRemovalTarget")
    );

    hub.answer(
        "RouteRemovalTarget",
        data(json!({ "applicationRoute": null })),
    )
    .answer("RouteRemove", data(json!({ "removeApplicationRoute": id })));
    let confirmed = remove(&hub, id, "--yes").await;
    assert_eq!(confirmed.code, 0, "{confirmed:?}");
    assert_eq!(confirmed.json(), id);
    let calls = hub.seen();
    let operations: Vec<_> = calls
        .iter()
        .skip(1)
        .map(|request| request.operation.as_str())
        .collect();
    assert_eq!(
        operations,
        ["RouteRemovalTarget", "RouteRemove", "RouteRemovalTarget"]
    );
    assert!(
        calls
            .iter()
            .all(|request| request.variables == json!({ "id": id }))
    );
    assert!(
        calls
            .iter()
            .all(|request| !request.query.contains("proofRecordValue"))
    );
}

#[tokio::test]
async fn h113_acknowledgement_without_absence_does_not_claim_success() {
    let case = fixture();
    let target = &case["routes"][0];
    let id = target["id"].as_str().expect("route id");
    let hub = hub().await;
    hub.answer(
        "RouteRemovalTarget",
        data(json!({ "applicationRoute": target })),
    )
    .answer("RouteRemove", data(json!({ "removeApplicationRoute": id })));
    let stale = remove(&hub, id, "--yes").await;
    assert_ne!(stale.code, 0, "{stale:?}");
    assert_eq!(stale.stdout, "");
    assert!(stale.stderr.contains("still returned a route"), "{stale:?}");
    assert_ne!(stale.error(), Value::Null);
    assert_eq!(
        hub.seen()
            .iter()
            .filter(|request| request.operation == "RouteRemove")
            .count(),
        1
    );
}

const REQUEST: &str = "0190a000-0000-7000-8013-000000000113";
const ROUTE: &str = "0190a000-0000-7000-8014-000000000113";
const APP: &str = "0190a000-0000-7000-8015-000000000113";
const DEVICE: &str = "0190a000-0000-7000-8016-000000000113";

fn pending() -> Value {
    json!({
        "id": REQUEST, "revision": 1, "expiresAt": "2026-12-11T00:30:00Z",
        "reviewPath": format!("/hosting/route-removals/{REQUEST}"), "state": "PENDING_REVIEW",
        "blocker": "OPERATOR_APPROVAL_REQUIRED", "receipt": null,
    })
}

async fn request(hub: &FakeHub, subcommand: &[&str]) -> Outcome {
    let mut args = vec!["route", "remove"];
    args.extend_from_slice(subcommand);
    args.extend(["--json", "--no-input", "--hub", &hub.origin]);
    Anima::new()
        .with("ANIMA_TOKEN", LOGIN_TOKEN)
        .run(&args)
        .await
}

#[tokio::test]
async fn h113_prepare_and_watch_only_use_the_exact_scoped_request() {
    let hub = hub().await;
    hub.answer(
        "PrepareHostingRouteRemoval",
        data(json!({ "prepareHostingRouteRemoval": pending() })),
    );
    let blocked = request(&hub, &["--request", ROUTE, "--name", "photos.example.net"]).await;
    assert_eq!(blocked.code, 2, "{blocked:?}");
    assert!(hub.seen().is_empty());
    let prepared = request(
        &hub,
        &[
            "--request",
            ROUTE,
            "--name",
            "photos.example.net",
            "--application",
            APP,
            "--device",
            DEVICE,
        ],
    )
    .await;
    assert_eq!(prepared.code, 0, "{prepared:?}");
    assert_eq!(prepared.json(), pending());

    let mut finished = pending();
    finished["state"] = json!("REMOVED");
    finished["blocker"] = Value::Null;
    finished["receipt"] = json!({ "routeId": ROUTE, "removedAt": "2026-12-11T00:01:00Z" });
    hub.answer(
        "HostingRouteRemovalStatus",
        data(json!({ "hostingRouteRemovalRequest": pending() })),
    )
    .answer(
        "HostingRouteRemovalStatus",
        data(json!({ "hostingRouteRemovalRequest": finished })),
    );
    let watched = request(&hub, &["--status", REQUEST, "--watch"]).await;
    assert_eq!(watched.code, 0, "{watched:?}");
    assert_eq!(
        watched.json(),
        json!({ "request": finished, "terminal": true, "checks": 2 })
    );
    let sent = hub.seen();
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[0].operation, "PrepareHostingRouteRemoval");
    assert_eq!(
        sent[0].variables["input"],
        json!({
            "routeId": ROUTE, "expectedName": "photos.example.net", "applicationId": APP, "deviceId": DEVICE,
        })
    );
    assert!(
        sent[1..]
            .iter()
            .all(|read| read.operation == "HostingRouteRemovalStatus"
                && read.variables == json!({ "id": REQUEST }))
    );
}

#[tokio::test]
async fn h113_status_rejects_a_different_or_an_incomplete_receipt() {
    let hub = hub().await;
    let mut different = pending();
    different["id"] = json!(ROUTE);
    let mut incomplete = pending();
    incomplete["state"] = json!("REMOVED");
    hub.answer(
        "HostingRouteRemovalStatus",
        data(json!({ "hostingRouteRemovalRequest": different })),
    )
    .answer(
        "HostingRouteRemovalStatus",
        data(json!({ "hostingRouteRemovalRequest": incomplete })),
    );
    for _ in 0..2 {
        let refused = request(&hub, &["--status", REQUEST]).await;
        assert_eq!(refused.code, 6, "{refused:?}");
        assert!(refused.stdout.is_empty());
    }
}
