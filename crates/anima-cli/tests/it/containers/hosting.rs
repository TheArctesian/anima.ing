//! H63 and H78, the same inventory and host refusal through the CLI and MCP.

use graphql_parser::query::{Definition, OperationDefinition, Selection, Value as GraphqlValue};
use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data, refusal};
use crate::kit::{Anima, Outcome};
use crate::mcp::session::{API_KEY, Desk, LOGIN_TOKEN, assert_protocol_only, hub};

const LIST: &str = "anima_container_list";
const CLOSED: &[&str] = &[
    "anima_application_history",
    "anima_container_log",
    "anima_container_logs",
    "anima_container_log_page",
    "anima_container_follow",
    "anima_container_follow_status",
    "anima_container_follow_stop",
    "anima_container_detail",
    "anima_container_inspect_full",
    "anima_container_prune",
    "anima_route_approve",
];

fn fixture() -> Value {
    serde_json::from_str(include_str!("hosting.json")).expect("the shared H63 fixture")
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().expect("a fixture string")
}

fn reason(case: &Value) -> &str {
    text(&case["refusal"], "message")
}

fn seed(hub: &FakeHub, case: &Value) {
    let mut row = case["container"].clone();
    row["environmentValues"] = json!([case["canary"]]);
    hub.answer("ContainerList", data(json!({ "containers": [row] })));
    deny_inventory(hub, case);
}

fn deny_inventory(hub: &FakeHub, case: &Value) {
    hub.answer(
        "ContainerList",
        refusal(text(&case["refusal"], "code"), reason(case)),
    );
}

async fn cli(hub: &FakeHub, id: &str) -> Outcome {
    Anima::new()
        .with("ANIMA_TOKEN", LOGIN_TOKEN)
        .run(&["containers", "list", id, "--json", "--hub", &hub.origin])
        .await
}

fn args(id: &str) -> Value {
    json!({ "device": id })
}

fn assert_refusal(answer: &Value, reason: &str) {
    assert_eq!(answer["isError"], true, "{answer}");
    assert!(answer["structuredContent"].is_null(), "{answer}");
    let message = answer["content"][0]["text"].as_str().expect("refusal text");
    assert!(message.contains(reason), "{message}");
}

fn assert_inventory_requests(hub: &FakeHub, requests: &[Option<&str>]) {
    let seen = hub.seen();
    assert_eq!(seen.len(), requests.len(), "{seen:?}");
    for (request, target) in seen.iter().zip(requests) {
        if let Some(target) = target {
            assert_eq!(request.operation, "ContainerList");
            assert_eq!(request.variables, json!({ "deviceId": target }));
            assert_inventory_selection(&request.query);
        } else {
            assert_eq!(request.operation, "Me");
            assert_eq!(query_root(&request.query), "me");
        }
    }
}

fn query_root(source: &str) -> String {
    let document = graphql_parser::parse_query::<String>(source).expect("a GraphQL document");
    let [Definition::Operation(OperationDefinition::Query(query))] =
        document.definitions.as_slice()
    else {
        panic!("one startup query expected");
    };
    let [Selection::Field(root)] = query.selection_set.items.as_slice() else {
        panic!("one startup selection expected");
    };
    root.name.clone()
}

fn assert_inventory_selection(source: &str) {
    let document = graphql_parser::parse_query::<String>(source).expect("a GraphQL document");
    let [Definition::Operation(OperationDefinition::Query(query))] =
        document.definitions.as_slice()
    else {
        panic!("one inventory query expected");
    };
    let [Selection::Field(root)] = query.selection_set.items.as_slice() else {
        panic!("one inventory root expected");
    };
    assert_eq!(root.name, "containers");
    assert_eq!(
        root.arguments,
        [(
            "deviceId".to_owned(),
            GraphqlValue::Variable("deviceId".to_owned())
        )]
    );
    let names: Vec<_> = root
        .selection_set
        .items
        .iter()
        .map(|item| {
            let Selection::Field(field) = item else {
                panic!("inventory selects scalar fields");
            };
            assert!(
                field.selection_set.items.is_empty(),
                "unexpected nested field: {}",
                field.name
            );
            field.name.as_str()
        })
        .collect();
    for wanted in ["id", "managedApplicationId", "state"] {
        assert!(names.contains(&wanted), "missing {wanted}: {names:?}");
    }
    for forbidden in [
        "environment",
        "environmentValues",
        "credential",
        "command",
        "log",
        "labels",
    ] {
        assert!(
            !names.contains(&forbidden),
            "selected {forbidden}: {names:?}"
        );
    }
}

#[tokio::test]
async fn h63_inventory_ids_and_hub_refusal_survive_cli_and_mcp() {
    let case = fixture();
    let readable = text(&case["readable"], "id");
    let denied = text(&case["denied"], "id");
    let hub = hub().await;
    seed(&hub, &case);
    seed(&hub, &case);
    let written = cli(&hub, readable).await;
    assert_eq!(written.code, 0, "{written:?}");
    written.assert_never_shows(text(&case, "canary"));
    let rows = written.json();
    assert_eq!(rows[0]["id"], case["container"]["id"]);
    assert_eq!(
        rows[0]["managedApplicationId"],
        case["container"]["managedApplicationId"]
    );
    assert_eq!(rows[0]["state"], case["container"]["state"]);
    assert!(rows[0].get("environmentValues").is_none());

    let refused = cli(&hub, denied).await;
    assert_eq!(refused.code, 6, "{refused:?}");
    assert!(refused.stdout.is_empty(), "{refused:?}");
    assert_eq!(refused.error()["code"], case["refusal"]["code"]);
    assert_eq!(refused.error()["message"], case["refusal"]["message"]);

    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    assert!(session.tool_names().await.iter().any(|name| name == LIST));
    let result = session.call(LIST, args(readable)).await;
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(result["structuredContent"]["containers"], rows);
    assert_refusal(&session.call(LIST, args(denied)).await, reason(&case));
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, LOGIN_TOKEN);
    assert_protocol_only(&printed, &stderr, text(&case, "canary"));
    assert_inventory_requests(
        &hub,
        &[
            Some(readable),
            Some(denied),
            None,
            Some(readable),
            Some(denied),
        ],
    );
}

#[tokio::test]
async fn h63_inventory_ask_and_off_gate_the_actual_hub_query() {
    let case = fixture();
    let denied = text(&case["denied"], "id");
    let hub = hub().await;
    deny_inventory(&hub, &case);
    for state in ["ask", "off"] {
        let desk = Desk::asking();
        desk.save_permissions(
            &hub.origin,
            &json!({ "read": "allow", "change": "allow", "tools": { (LIST): state } }),
        );
        let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
        assert_eq!(
            session.tool_names().await.iter().any(|name| name == LIST),
            state == "ask"
        );
        let before = hub.seen().len();
        session.approval = Some(json!({ "action": "accept", "content": { "approve": false } }));
        assert_refusal(&session.call(LIST, args(denied)).await, "ask the operator");
        assert_eq!(hub.seen().len(), before);
        if state == "ask" {
            assert_eq!(session.asked.len(), 1);
            session.approval = Some(json!({ "action": "accept", "content": { "approve": true } }));
            assert_refusal(&session.call(LIST, args(denied)).await, reason(&case));
            assert_eq!(session.asked.len(), 2);
        } else {
            assert_eq!(session.asked, Vec::<Value>::new());
        }
        session.finish().await;
    }
    assert_inventory_requests(&hub, &[None, Some(denied), None]);
}

#[tokio::test]
async fn h63_direct_restricted_mcp_calls_stop_before_the_hub() {
    let case = fixture();
    let readable = text(&case["readable"], "id");
    let hub = hub().await;
    for token in [LOGIN_TOKEN, API_KEY] {
        let desk = Desk::new();
        desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
        let (mut session, _) = desk.start(&hub, token, &[]).await;
        let names = session.tool_names().await;
        for expected in [LIST, "anima_catalogue_install"] {
            assert!(names.iter().any(|name| name == expected), "{expected}");
        }
        assert_eq!(
            names.iter().any(|name| name == "anima_device_update"),
            token == LOGIN_TOKEN
        );
        let before = hub.seen().len();
        for forbidden in CLOSED {
            assert!(names.iter().all(|name| name != forbidden), "{forbidden}");
            assert_refusal(
                &session.call(forbidden, args(readable)).await,
                "ask the operator",
            );
        }
        assert_eq!(hub.seen().len(), before);
        session.finish().await;
    }
}
