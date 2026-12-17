//! H88 removal review through the actual CLI and read-only MCP transport.

use super::super::{API_KEY, DEVICE, Desk, TOKEN, data, hub, refusal, selection};
use crate::kit::{Outcome, fake_hub::FakeHub};
use crate::mcp::session::after_sign_in;
use serde_json::{Value, json};

const APP: &str = "0190a000-0000-7000-8400-000000000088";
const OTHER: &str = "0190a000-0000-7000-8400-000000000099";
const ROUTE: &str = "0190a000-0000-7000-8500-000000000088";
const CANARY: &str = "/srv/private-plan-canary";

fn members() -> Value {
    data(json!({ "containers": [
        { "id": "a".repeat(64), "managedApplicationId": APP, "name": "api", "image": "registry.test:5000/web/api:1", "composeWorkingDir": CANARY },
        { "id": "b".repeat(64), "managedApplicationId": APP, "name": CANARY, "image": CANARY },
        { "id": "c".repeat(64), "managedApplicationId": null, "name": "api", "image": "must-not-appear:1" },
    ] }))
}

async fn cli(hub: &FakeHub, application: &str) -> Outcome {
    let line = format!("application remove-plan {application} --device {DEVICE} --json");
    hub.operator(TOKEN).run(&line).await
}

fn seed_removal_plan(hub: &FakeHub) {
    hub.answer("RemovalPlanMembers", members());
    hub.answer("RemovalPlanRoutes", data(json!({ "applicationRoutes": [
        { "id": ROUTE, "name": "photos.example.test", "applicationId": APP, "deviceId": DEVICE, "proofRecordValue": CANARY },
        { "id": OTHER, "name": "other.example.test", "applicationId": APP, "deviceId": OTHER }
    ] })));
}

#[tokio::test]
async fn h88_cli_and_read_only_mcp_only_report_exact_scoped_removal_evidence() {
    let hub = hub().await;
    seed_removal_plan(&hub);
    let cli = cli(&hub, APP).await;
    cli.succeeds();
    assert!(!cli.stdout.contains(CANARY));
    let expected = cli.json();
    assert_eq!(
        expected["containers"],
        json!([
            { "id": "a".repeat(64), "name": "api", "observedImage": "registry.test:5000/web/api:1" },
            { "id": "b".repeat(64), "name": null, "observedImage": null }
        ])
    );
    assert_eq!(
        expected["routeReferences"],
        json!([{ "id": ROUTE, "name": "photos.example.test" }])
    );
    assert_eq!(expected["routeRead"], "scope_mismatch");
    assert_eq!(expected["retainDataByDefault"], true);
    assert_eq!(expected["purgeRequiresLocalPermission"], true);
    for unknown in ["volumeOwnership", "bindFolders", "imageOwnership"] {
        assert_eq!(expected[unknown], "unknown");
    }

    let mut session = Desk::new().open(&hub, API_KEY, &[]).await;
    let answer = session
        .tool(
            "anima_application_remove_plan",
            json!({ "applicationId": APP, "deviceId": DEVICE }),
        )
        .await;
    assert_eq!(answer, expected);
    let names = session.tool_names().await;
    assert!(!names.iter().any(|name| name == "anima_application_remove"));
    session.end(API_KEY).await;

    for request in after_sign_in(&hub) {
        match request.operation.as_str() {
            "RemovalPlanMembers" => {
                assert_eq!(request.variables, json!({ "deviceId": DEVICE }));
                let root = selection::root(&request.query, "containers", &["deviceId"]);
                assert_eq!(
                    selection::children(&root),
                    ["id", "name", "image", "managedApplicationId"]
                );
            }
            "RemovalPlanRoutes" => {
                assert_eq!(request.variables, json!({ "applicationId": APP }));
                let root = selection::root(&request.query, "applicationRoutes", &["applicationId"]);
                assert_eq!(
                    selection::children(&root),
                    ["id", "name", "applicationId", "deviceId"]
                );
            }
            other => panic!("unexpected Hub operation {other}"),
        }
    }
}

#[tokio::test]
async fn h88_unread_routes_stay_unknown_and_unmatched_application_reads_no_routes() {
    let hub = hub().await;
    hub.answer("RemovalPlanMembers", members());
    hub.answer(
        "RemovalPlanRoutes",
        refusal("UNAVAILABLE", "No route evidence."),
    );
    let unmatched = cli(&hub, OTHER).await;
    unmatched.exits(3);
    assert!(
        hub.seen()
            .iter()
            .all(|request| request.operation != "RemovalPlanRoutes")
    );
    let selected = cli(&hub, APP).await;
    selected.succeeds();
    assert_eq!(selected.json()["routeRead"], "unavailable");
    assert_eq!(selected.json()["routeReferences"], Value::Array(vec![]));
}

#[tokio::test]
async fn h107_removal_status_distinguishes_unavailable_from_a_reported_zero() {
    const RECEIPT: &str = "0190a000-0000-7000-8500-000000000107";
    for count in [None, Some(0)] {
        let observed = count.map(|count| json!({"count":count,"bytes":0.0}));
        let receipt = json!({
            "id": RECEIPT, "applicationId": APP, "deviceId": DEVICE, "state":"done",
            "reason":null, "volumes":true, "images":false,
            "removed": {"containers":{"count":1,"bytes":0.0},"networks":{"count":1,"bytes":0.0},
                        "volumes":observed,"images":null}
        });
        let hub = hub().await;
        hub.answer(
            "ApplicationRemoveStatus",
            data(json!({"applicationRemove":receipt})),
        );
        let operator = hub.operator(API_KEY);
        let line = format!("containers remove-status {RECEIPT}");
        let human = operator.run(&line).await;
        human.succeeds();
        let reported = human
            .stdout
            .lines()
            .find(|line| line.contains("Reported volume count"));
        let value = count.map_or_else(|| "Unavailable".to_owned(), |count| count.to_string());
        assert!(
            reported.is_some_and(|line| line.trim_end().ends_with(&value)),
            "{human:?}"
        );

        let cli = operator.run(&format!("{line} --json")).await;
        assert_eq!(cli.succeeds().json(), receipt);
        let mut session = Desk::new().open(&hub, API_KEY, &[]).await;
        let mcp = session
            .tool("anima_application_remove_status", json!({"id":RECEIPT}))
            .await;
        assert_eq!(mcp["removal"], receipt);
        session.end(API_KEY).await;
        let reads = after_sign_in(&hub);
        assert_eq!(reads.len(), 3);
        assert!(
            reads
                .iter()
                .all(|call| call.operation == "ApplicationRemoveStatus"
                    && call.variables == json!({"id":RECEIPT}))
        );
    }
}
