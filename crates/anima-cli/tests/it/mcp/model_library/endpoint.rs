//! H102's model address status is a read-only Hub projection for an exact target.

use graphql_parser::{parse_query, query};
use serde_json::json;

use super::{ADDRESS, API_KEY, Desk, anima, assert_protocol_only, data, hub};
use crate::kit::fake_hub::FakeHub;

const DEVICE: &str = "0190a000-0000-7000-8002-000000000002";
const OTHER: &str = "0190a000-0000-7000-8002-000000000003";
const SECRET_CANARY: &str = "synthetic-restricted-field";

#[tokio::test]
async fn h102_cli_and_mcp_agree_on_exact_machine_alias_and_off_host_boundary() {
    let hub = hub().await;
    hub.answer(
        "ModelEndpoint",
        data(json!({
            "device": { "id": DEVICE, "name": "atlas", "os": "MACOS" },
            "libraryModel": { "name": "qwen3", "aliases": ["coder"], "variants": [
                { "tag": "8b-q4_k_m", "address": ADDRESS },
                { "tag": "4b", "address": "qwen3:4b" }
            ] },
            "modelAddressModels": [
                { "id": "coder", "anima": { "alias": "qwen3", "variants": [] } },
                { "id": "qwen3", "anima": { "alias": null, "variants": [
                    { "tag": "8b-q4_k_m", "copies": [
                        { "node": { "id": OTHER }, "load": "active" },
                        { "node": { "id": DEVICE }, "load": "ready" }
                    ] },
                    { "tag": "4b", "copies": [{ "node": { "id": OTHER }, "load": "ready" }] }
                ] } }
            ],
            "modelKey": { "value": SECRET_CANARY }
        })),
    );
    let cli = anima(&hub, &["model", "endpoint", DEVICE, "coder", "--json"]).await;
    assert_eq!(cli.code, 0, "{cli:?}");
    assert!(!cli.stdout.contains(SECRET_CANARY));
    let value = cli.json();
    assert_eq!(value["device"]["id"], DEVICE);
    assert_eq!(value["model"], "qwen3");
    assert_eq!(value["requested"], "coder");
    assert_eq!(value["aliases"], json!(["coder"]));
    assert_eq!(value["localAddress"], "host_only_unverified");
    assert_eq!(
        value["variants"],
        json!([
            {"address": ADDRESS, "catalogueLoads": ["ready"]},
            {"address": "qwen3:4b", "catalogueLoads": []}
        ])
    );

    let (mut session, _) = Desk::new().start(&hub, API_KEY, &[]).await;
    let result = session
        .call(
            "anima_model_endpoint",
            json!({ "device": DEVICE, "model": "coder" }),
        )
        .await;
    assert_eq!(result["structuredContent"]["endpoint"], value, "{result}");
    assert!(!result.to_string().contains(SECRET_CANARY));
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
    assert_endpoint_requests(&hub);
}

fn assert_endpoint_requests(hub: &FakeHub) {
    let sent: Vec<_> = hub
        .seen()
        .into_iter()
        .filter(|r| r.operation == "ModelEndpoint")
        .collect();
    assert_eq!(sent.len(), 2);
    for request in sent {
        assert_eq!(
            request.variables,
            json!({ "device": DEVICE, "target": "coder" })
        );
        assert_read_projection(&request.query);
    }
}

fn assert_read_projection(text: &str) {
    let query = parse_query::<String>(text).expect("GraphQL");
    let [query::Definition::Operation(query::OperationDefinition::Query(op))] =
        query.definitions.as_slice()
    else {
        panic!("exactly one read");
    };
    let [
        query::Selection::Field(device),
        query::Selection::Field(model),
        query::Selection::Field(catalogue),
    ] = op.selection_set.items.as_slice()
    else {
        panic!("exactly three safe read roots");
    };
    assert_eq!(device.name, "device");
    assert_eq!(
        device.arguments,
        [("id".to_owned(), query::Value::Variable("device".to_owned()))]
    );
    assert_eq!(model.name, "libraryModel");
    assert_eq!(
        model.arguments,
        [(
            "name".to_owned(),
            query::Value::Variable("target".to_owned())
        )]
    );
    assert_eq!(catalogue.name, "modelAddressModels");
    assert!(!text.contains("Credential") && !text.contains("modelKey") && !text.contains("host"));
}

#[tokio::test]
async fn h102_tagged_alias_has_no_endpoint_and_windows_has_no_local_address() {
    let hub = hub().await;
    hub.answer(
        "ModelEndpoint",
        data(json!({
            "device": { "id": DEVICE, "name": "atlas", "os": "WINDOWS" },
            "libraryModel": { "name": "qwen3", "aliases": ["coder"], "variants": [
                { "tag": "8b-q4_k_m", "address": ADDRESS }
            ] },
            "modelAddressModels": []
        })),
    );
    let command = anima(
        &hub,
        &["model", "endpoint", DEVICE, "coder:8b-q4_k_m", "--json"],
    )
    .await;
    assert_eq!(command.code, 3, "{command:?}");
    let command = anima(&hub, &["model", "endpoint", DEVICE, ADDRESS, "--json"]).await;
    assert_eq!(command.code, 0, "{command:?}");
    assert_eq!(command.json()["localAddress"], "unsupported_platform");
}
