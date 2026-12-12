//! H88 removal review through the actual CLI and read-only MCP transport.

use super::super::{API_KEY, Anima, DEVICE, Desk, TOKEN, assert_protocol_only, data, hub, refusal};
use crate::kit::{Outcome, fake_hub::FakeHub};
use graphql_parser::query::{Definition, OperationDefinition, Selection, Value as Input};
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
    Anima::new()
        .with("ANIMA_TOKEN", TOKEN)
        .run(&[
            "application",
            "remove-plan",
            application,
            "--device",
            DEVICE,
            "--hub",
            &hub.origin,
            "--json",
        ])
        .await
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
    assert_eq!(cli.code, 0, "{cli:?}");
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

    let (mut session, _) = Desk::new().start(&hub, API_KEY, &[]).await;
    let answer = session
        .call(
            "anima_application_remove_plan",
            json!({ "applicationId": APP, "deviceId": DEVICE }),
        )
        .await;
    assert_eq!(answer["structuredContent"], expected, "{answer}");
    let names = session.tool_names().await;
    assert!(!names.iter().any(|name| name == "anima_application_remove"));
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);

    for request in hub.seen() {
        match request.operation.as_str() {
            "Me" | "KeyPermissions" => {}
            "RemovalPlanMembers" => {
                assert_eq!(request.variables, json!({ "deviceId": DEVICE }));
                assert_selection(
                    &request.query,
                    (&request.operation, "containers", "deviceId"),
                    &["id", "name", "image", "managedApplicationId"],
                );
            }
            "RemovalPlanRoutes" => {
                assert_eq!(request.variables, json!({ "applicationId": APP }));
                assert_selection(
                    &request.query,
                    (&request.operation, "applicationRoutes", "applicationId"),
                    &["id", "name", "applicationId", "deviceId"],
                );
            }
            other => panic!("unexpected Hub operation {other}"),
        }
    }
}

fn assert_selection(
    source: &str,
    (operation, root, variable): (&str, &str, &str),
    fields: &[&str],
) {
    let document = graphql_parser::parse_query::<String>(source).expect("GraphQL");
    let selected = document
        .definitions
        .iter()
        .find_map(|definition| match definition {
            Definition::Operation(OperationDefinition::Query(query))
                if query.name.as_deref() == Some(operation) =>
            {
                Some(query)
            }
            _ => None,
        })
        .expect("expected read operation");
    let [Selection::Field(field)] = selected.selection_set.items.as_slice() else {
        panic!("one root");
    };
    assert_eq!(field.name, root);
    assert_eq!(
        field.arguments,
        [(variable.to_owned(), Input::Variable(variable.to_owned()))]
    );
    let selected: Vec<_> = field
        .selection_set
        .items
        .iter()
        .map(|selection| match selection {
            Selection::Field(child) => child.name.as_str(),
            _ => panic!("only explicit metadata fields"),
        })
        .collect();
    assert_eq!(selected, fields);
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
    assert_eq!(unmatched.code, 3, "{unmatched:?}");
    assert!(
        hub.seen()
            .iter()
            .all(|request| request.operation != "RemovalPlanRoutes")
    );
    let selected = cli(&hub, APP).await;
    assert_eq!(selected.code, 0, "{selected:?}");
    assert_eq!(selected.json()["routeRead"], "unavailable");
    assert_eq!(selected.json()["routeReferences"], Value::Array(vec![]));
}
