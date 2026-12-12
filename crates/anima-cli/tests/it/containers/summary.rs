use graphql_parser::query::{Definition, OperationDefinition, Selection};
use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data};
use crate::mcp::session::{API_KEY, Desk, Session, hub};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000002";
const CONTAINER: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SIBLING: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab";
const TOOL: &str = "anima_container_inspect";
const OPERATION: &str = "ContainerInventorySummary";
const PRIVATE: &str = "private-h79-test-canary";

fn observed() -> Value {
    json!({
        "containerId": CONTAINER, "name": "relay", "image": "example.invalid/relay:1",
        "observedState": "RUNNING", "observedHealth": "UNHEALTHY", "ports": ["0.0.0.0:18080->8080/tcp"],
        "createdAt": "2026-11-18T18:00:00Z", "managedApplicationId": null,
    })
}

fn seed(hub: &FakeHub) {
    let mut exact = observed();
    for private in [
        "status",
        "command",
        "environmentNames",
        "environmentValues",
        "mounts",
        "labels",
        "networks",
        "processes",
        "restartCount",
        "startedAt",
        "uptime",
        "configuration",
        "composeWorkingDir",
        "queueResult",
    ] {
        exact[private] = json!(PRIVATE);
    }
    let mut sibling = observed();
    sibling["containerId"] = json!(SIBLING);
    sibling["observedHealth"] = json!("HEALTHY");
    hub.answer(OPERATION, data(json!({ "containers": [sibling, exact] })));
}

fn assert_inventory_selection(source: &str) {
    let document = graphql_parser::parse_query::<String>(source).unwrap();
    let [Definition::Operation(OperationDefinition::Query(query))] =
        document.definitions.as_slice()
    else {
        panic!("exactly one ordinary query")
    };
    let [Selection::Field(root)] = query.selection_set.items.as_slice() else {
        panic!("exactly one inventory root")
    };
    assert_eq!(root.name, "containers");
    let selected: Vec<_> = root
        .selection_set
        .items
        .iter()
        .map(|field| match field {
            Selection::Field(field) if field.selection_set.items.is_empty() => {
                (field.alias.as_deref(), field.name.as_str())
            }
            _ => panic!("inventory selects only flat fields"),
        })
        .collect();
    assert_eq!(
        selected,
        [
            (Some("containerId"), "id"),
            (None, "name"),
            (None, "image"),
            (Some("observedState"), "state"),
            (Some("observedHealth"), "health"),
            (None, "ports"),
            (None, "createdAt"),
            (None, "managedApplicationId"),
        ]
    );
}

#[tokio::test]
async fn h79_cli_and_mcp_agree_on_the_exact_safe_inventory_and_drop_private_fields() {
    let hub = hub().await;
    seed(&hub);
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "off" }));
    let (status, stdout, stderr) = desk
        .run(
            API_KEY,
            &[
                "containers",
                "inspect",
                DEVICE,
                CONTAINER,
                "--summary",
                "--json",
                "--hub",
                &hub.origin,
            ],
        )
        .await;
    assert_eq!(status, 0, "{stderr}");
    let mut expected = observed();
    expected["deviceId"] = json!(DEVICE);
    let expected = json!({ "summary": expected });
    assert_eq!(serde_json::from_str::<Value>(&stdout).unwrap(), expected);
    assert!(!stdout.contains(PRIVATE));

    let (mut mcp, _) = desk.start(&hub, API_KEY, &[]).await;
    let result = mcp
        .call(
            TOOL,
            json!({ "deviceId": DEVICE, "containerId": CONTAINER }),
        )
        .await;
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(result["structuredContent"], expected);
    assert!(!result.to_string().contains(PRIVATE));
    assert_no_full_or_inexact_request(&mut mcp).await;
    mcp.finish().await;

    assert_summary_requests(&hub);
}

async fn assert_no_full_or_inexact_request(mcp: &mut Session) {
    for input in [
        json!({ "deviceId": DEVICE, "containerId": CONTAINER, "full": true }),
        json!({ "deviceId": DEVICE, "containerId": &CONTAINER[..12] }),
        json!({ "deviceId": "atlas", "containerId": CONTAINER }),
    ] {
        assert_eq!(mcp.call(TOOL, input).await["isError"], true);
    }
}

fn assert_summary_requests(hub: &FakeHub) {
    let queries: Vec<_> = hub
        .seen()
        .into_iter()
        .filter(|call| !matches!(call.operation.as_str(), "Me" | "KeyPermissions"))
        .collect();
    assert_eq!(queries.len(), 2);
    for call in queries {
        assert_eq!(call.operation, OPERATION);
        assert_eq!(call.variables, json!({ "deviceId": DEVICE }));
        assert_inventory_selection(&call.query);
    }
}
