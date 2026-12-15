//! H89 sends only the exact read projection and preserves scoped refusals.

mod diff;
mod restart;
use graphql_parser::query::{Definition, Field, OperationDefinition, Selection, Value as Input};
use serde_json::{Value, json};

use crate::kit::{
    Anima, Outcome,
    fake_hub::{FakeHub, data, refusal},
};
use crate::mcp::session::{API_KEY, Desk, LOGIN_TOKEN, hub_holding};

const APPLICATION: &str = "0190a000-0000-7000-8002-000000000011";
const DEVICE: &str = "0190a000-0000-7000-8002-000000000101";
const OTHER: &str = "0190a000-0000-7000-8002-000000000102";
const TOOL: &str = "anima_application_config";
const QUERY: &str = "ApplicationConfiguration";
const CANARY: &str = "synthetic-private-compose-canary";

fn observation((device, limit): (&str, &str)) -> Value {
    data(json!({"managedApplicationConfig": {
        "applicationId": APPLICATION, "deviceId": device, "state": "RECORDED", "compose": CANARY,
        "recorded": {
            "version": "0190a000-0000-7000-8002-000000000021", "recordedAt": "2026-12-11T12:00:00Z",
            "services": [{"service":"worker", "environment":CANARY,
                "restartPolicy":{"mode":"ON_FAILURE", "failureLimit":limit}}]
        }
    }}))
}

async fn cli(hub: &FakeHub, token: &str, format: &[&str]) -> Outcome {
    let mut arguments = vec![
        "application",
        "config",
        APPLICATION,
        "--device",
        DEVICE,
        "--hub",
        &hub.origin,
    ];
    arguments.extend_from_slice(format);
    Anima::new()
        .with("ANIMA_TOKEN", token)
        .run(&arguments)
        .await
}

fn children<'a>(items: &'a [Selection<'_, String>]) -> Vec<&'a str> {
    items
        .iter()
        .map(|item| match item {
            Selection::Field(field) => field.name.as_str(),
            _ => panic!("explicit projected field"),
        })
        .collect()
}

fn field<'a, 'b>(parent: &'a Field<'b, String>, name: &str) -> &'a Field<'b, String> {
    parent
        .selection_set
        .items
        .iter()
        .find_map(|selection| match selection {
            Selection::Field(field) if field.name == name => Some(field),
            _ => None,
        })
        .expect("selected child")
}

fn assert_projection(query: &str) {
    let document = graphql_parser::parse_query::<String>(query).expect("GraphQL");
    let [Definition::Operation(OperationDefinition::Query(operation))] =
        document.definitions.as_slice()
    else {
        panic!("one query");
    };
    let [Selection::Field(root)] = operation.selection_set.items.as_slice() else {
        panic!("one settings root");
    };
    assert_eq!(root.name, "managedApplicationConfig");
    let arguments = ["applicationId", "deviceId"]
        .map(|name| (name.to_owned(), Input::Variable(name.to_owned())));
    assert_eq!(root.arguments, arguments);
    assert_eq!(
        children(&root.selection_set.items),
        ["applicationId", "deviceId", "state", "recorded"]
    );
    let recorded = field(root, "recorded");
    assert_eq!(
        children(&recorded.selection_set.items),
        ["version", "recordedAt", "services"]
    );
    let services = field(recorded, "services");
    assert_eq!(
        children(&services.selection_set.items),
        ["service", "restartPolicy"]
    );
    assert_eq!(
        children(&field(services, "restartPolicy").selection_set.items),
        ["mode", "failureLimit"]
    );
}

#[tokio::test]
async fn h89_cli_and_mcp_share_the_exact_read_and_hide_private_fields() {
    let hub = hub_holding(json!(["APPLICATION_CONFIGURATION"])).await;
    hub.answer(QUERY, observation((DEVICE, "3")))
        .answer(QUERY, observation((DEVICE, "3")));
    let output = cli(&hub, API_KEY, &["--json"]).await;
    assert_eq!(output.code, 0, "{output:?}");
    assert!(!output.stdout.contains(CANARY));
    assert_eq!(
        output.json()["configuration"]["recorded"]["services"][0]["restartPolicy"]["failureLimit"],
        "3"
    );
    let reliability = &output.json()["reliability"];
    assert_eq!(reliability["downtimeThresholdSeconds"], 900);
    assert_eq!(reliability["downtimeThresholdIsDefault"], true);
    assert_eq!(reliability["downtimeOverrideSeconds"], Value::Null);
    assert_eq!(reliability["action"]["supervisorRestartsExit"], true);
    assert_eq!(reliability["action"]["rollsBack"], false);
    assert_eq!(reliability["action"]["movesWorkload"], false);
    assert_eq!(reliability["activeFailover"], "health_check_restart");
    assert_eq!(reliability["methods"].as_array().map(Vec::len), Some(5));
    assert_eq!(reliability["methods"][0]["wired"], true);
    assert_eq!(reliability["methods"][1]["wired"], false);
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--read-only"]).await;
    assert!(session.tool_names().await.iter().any(|name| name == TOOL));
    let response = session
        .call(TOOL, json!({"applicationId":APPLICATION,"deviceId":DEVICE}))
        .await;
    assert_eq!(response["isError"], false, "{response}");
    assert_eq!(response["structuredContent"], output.json());
    session.finish().await;
    let calls = hub.seen();
    let observations: Vec<_> = calls
        .iter()
        .filter(|call| call.operation == QUERY)
        .collect();
    assert_eq!(observations.len(), 2);
    for call in observations {
        assert_eq!(
            call.variables,
            json!({"applicationId":APPLICATION,"deviceId":DEVICE})
        );
        assert_projection(&call.query);
    }
    assert!(
        calls
            .iter()
            .all(|call| matches!(call.operation.as_str(), QUERY | "Me" | "KeyPermissions"))
    );
}

#[tokio::test]
async fn h89_cli_preserves_unavailable_and_refuses_other_machines() {
    let hub = FakeHub::start().await;
    hub.answer(QUERY, data(json!({"managedApplicationConfig":null})))
        .answer(QUERY, observation((OTHER, "3")))
        .answer(
            QUERY,
            refusal(
                "FORBIDDEN",
                "This credential cannot read application configuration.",
            ),
        );
    let unavailable = cli(&hub, LOGIN_TOKEN, &["--json"]).await;
    assert_eq!(unavailable.code, 0, "{unavailable:?}");
    assert!(unavailable.json()["configuration"].is_null());
    assert_eq!(
        unavailable.json()["reliability"]["downtimeThresholdSeconds"],
        900
    );
    assert_eq!(
        unavailable.json()["reliability"]["action"]["supervisorRestartsExit"],
        false
    );
    assert_eq!(
        unavailable.json()["reliability"]["action"]["movesWorkload"],
        false
    );
    let wrong = cli(&hub, LOGIN_TOKEN, &["--json"]).await;
    assert_ne!(wrong.code, 0, "{wrong:?}");
    assert!(!wrong.stdout.contains(CANARY));
    let denied = cli(&hub, API_KEY, &["--json"]).await;
    assert_eq!(denied.code, 5, "{denied:?}");
    let calls = hub.seen();
    assert_eq!(
        calls.iter().filter(|call| call.operation == QUERY).count(),
        3
    );
    assert!(
        calls
            .iter()
            .all(|call| matches!(call.operation.as_str(), QUERY | "Me" | "KeyPermissions"))
    );
}

#[tokio::test]
async fn h89_history_permission_does_not_grant_configuration() {
    let hub = hub_holding(json!(["APPLICATION_HISTORY"])).await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--read-only"]).await;
    assert!(!session.tool_names().await.iter().any(|name| name == TOOL));
    assert_eq!(
        session
            .call(TOOL, json!({"applicationId":APPLICATION,"deviceId":DEVICE}))
            .await["isError"],
        true
    );
    session.finish().await;
    assert!(
        hub.seen()
            .iter()
            .all(|call| matches!(call.operation.as_str(), "Me" | "KeyPermissions"))
    );
}

#[tokio::test]
async fn h89_explicit_zero_renders_uncapped_and_json_preserves_the_declaration() {
    let hub = FakeHub::start().await;
    hub.answer(QUERY, observation((DEVICE, "0")));
    let readable = cli(&hub, LOGIN_TOKEN, &[]).await;
    assert_eq!(readable.code, 0, "{readable:?}");
    assert!(
        readable.stdout.contains("On failure (no retry limit)"),
        "{readable:?}"
    );
    assert!(!readable.stdout.contains("0 retries"));
    let machine = cli(&hub, LOGIN_TOKEN, &["--json"]).await;
    assert_eq!(machine.code, 0, "{machine:?}");
    assert_eq!(
        machine.json()["configuration"]["recorded"]["services"][0]["restartPolicy"]["failureLimit"],
        "0"
    );
}
