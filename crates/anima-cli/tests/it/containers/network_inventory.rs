//! H83: observed ports, networks and image states use the existing safe read paths.

use graphql_parser::query::{Definition, OperationDefinition, Selection, Value as GraphqlValue};
use serde_json::{Value, json};

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data};
use crate::mcp::session::{API_KEY, Desk, hub};

const VIEWS: [(&str, &str, &str, &str, &str); 3] = [
    (
        "list",
        "anima_container_list",
        "ContainerList",
        "containers",
        "containers",
    ),
    (
        "updates",
        "anima_container_updates",
        "ContainerUpdateList",
        "containerImageUpdates",
        "updates",
    ),
    (
        "networks",
        "anima_container_networks",
        "ContainerNetworkList",
        "containerNetworks",
        "networks",
    ),
];

#[tokio::test]
async fn h83_inventory_agrees_on_observed_ports_membership_and_image_states() {
    let fixture: Value =
        serde_json::from_str(include_str!("network_inventory.json")).expect("synthetic inventory");
    let device = fixture["machines"][0]["id"].as_str().expect("machine id");
    let hub = hub().await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    for (command, tool, operation, root, result) in VIEWS {
        hub.answer(operation, data(json!({ (root): fixture[result] })));
        let cli = Anima::new()
            .with("ANIMA_TOKEN", API_KEY)
            .run(&[
                "containers",
                command,
                device,
                "--json",
                "--hub",
                &hub.origin,
            ])
            .await;
        assert_eq!(cli.code, 0, "{cli:?}");
        let response = session.call(tool, json!({"device": device})).await;
        assert_eq!(response["isError"], false, "{response}");
        assert_eq!(response["structuredContent"][result], cli.json());
        let rows = cli.json();
        match result {
            "containers" => {
                assert_eq!(rows[0]["ports"], json!(["0.0.0.0:8080->80/tcp", "443/tcp"]));
            }
            "updates" => {
                assert_eq!(rows[0]["state"], "NEWER_IMAGE");
                assert_eq!(rows[1]["state"], "NOT_KNOWN");
                assert_eq!(rows[1]["registryDigest"], Value::Null);
                assert_eq!(rows[2]["state"], "UP_TO_DATE");
                assert_eq!(response["structuredContent"]["newer"], 1);
            }
            "networks" => assert_eq!(rows[0]["containers"], json!(["paper-web", "paper-worker"])),
            _ => panic!("unknown inventory projection"),
        }
    }
    session.finish().await;
    verify_reads(&hub, device);
}

fn verify_reads(hub: &FakeHub, device: &str) {
    let reads = hub.seen();
    let mut expected = vec!["Me", "KeyPermissions"];
    expected.extend(
        VIEWS
            .iter()
            .flat_map(|(_, _, operation, _, _)| [*operation; 2]),
    );
    assert_eq!(
        reads
            .iter()
            .map(|read| read.operation.as_str())
            .collect::<Vec<_>>(),
        expected
    );
    let (pairs, remainder) = reads[2..].as_chunks::<2>();
    assert!(remainder.is_empty());
    for (pair, (_, _, _, root, _)) in pairs.iter().zip(VIEWS) {
        for read in pair {
            assert_eq!(read.variables, json!({"deviceId": device}));
            assert_read(&read.query, root);
        }
    }
}

fn assert_read(source: &str, expected: &str) {
    let document = graphql_parser::parse_query::<String>(source).expect("a GraphQL query");
    let [Definition::Operation(OperationDefinition::Query(query))] =
        document.definitions.as_slice()
    else {
        panic!("one inventory query");
    };
    let [Selection::Field(root)] = query.selection_set.items.as_slice() else {
        panic!("only the scoped inventory root");
    };
    assert_eq!(root.name, expected);
    assert_eq!(
        root.arguments,
        [(
            "deviceId".to_owned(),
            GraphqlValue::Variable("deviceId".to_owned())
        )]
    );
}
