//! H113: the existing direct path reviews one route and confirms it with a fresh read.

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
