//! HOST-018 uses one exact inventory read for both external transports.

use graphql_parser::query::{Definition, Field, OperationDefinition, Selection, Value as Input};
use serde_json::{Value, json};

use super::{API_KEY, Anima, DEVICE, Desk, FakeHub, assert_protocol_only, data, hub, refusal};
use crate::kit::Outcome;

const TOOL: &str = "anima_container_list";
const READ: &str = "ContainerUsageList";
const CANARY: &str = "private-metadata-not-in-current-usage";
const SAMPLE_AT: &str = "2026-12-11T20:00:00Z";

fn observations() -> Value {
    json!([
        { "id": "a".repeat(64), "name": "running", "usage": {
            "cpuPercent": 0.0, "memoryBytes": 1024.0, "memoryLimitBytes": 8192.0, "at": SAMPLE_AT
        } },
        { "id": "b".repeat(64), "name": "partial", "usage": {
            "cpuPercent": null, "memoryBytes": 0.0, "memoryLimitBytes": null, "at": SAMPLE_AT
        } },
        { "id": "c".repeat(64), "name": "expired", "usage": null },
        { "id": "d".repeat(64), "name": "unobserved", "usage": null }
    ])
}

fn replies(hub: &FakeHub) -> Value {
    let rows = observations();
    let mut transport = rows.clone();
    transport[0]["composeWorkingDir"] = json!(CANARY);
    transport[0]["usage"]["hidden"] = json!(CANARY);
    hub.answer(READ, data(json!({ "containers": transport })));
    rows
}

async fn cli(hub: &FakeHub, json_output: bool) -> Outcome {
    let mut args = vec![
        "containers",
        "list",
        DEVICE,
        "--usage",
        "--hub",
        &hub.origin,
    ];
    if json_output {
        args.push("--json");
    }
    Anima::new().with("ANIMA_TOKEN", API_KEY).run(&args).await
}

fn usage_args() -> Value {
    json!({ "device": DEVICE, "usage": true })
}

#[tokio::test]
async fn h10_cli_and_mcp_share_current_partial_and_absent_container_usage() {
    let hub = hub().await;
    let expected = replies(&hub);
    replies(&hub);
    replies(&hub);
    let result = cli(&hub, true).await;
    assert_eq!(result.code, 0, "{result:?}");
    assert_eq!(result.json(), expected);
    result.assert_never_shows(CANARY);

    let table = cli(&hub, false).await;
    assert_eq!(table.code, 0, "{table:?}");
    for label in ["0%", "1024", "8192", SAMPLE_AT, "Unavailable"] {
        assert!(table.stdout.contains(label), "{table:?}");
    }
    table.assert_never_shows(CANARY);

    let (mut session, _) = Desk::new().start(&hub, API_KEY, &[]).await;
    let answer = session.call(TOOL, usage_args()).await;
    assert_eq!(answer["isError"], false, "{answer}");
    assert_eq!(
        answer["structuredContent"],
        json!({ "containers": expected, "count": 4 })
    );
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
    assert_protocol_only(&printed, &stderr, CANARY);
    assert_reads(&hub, 3);
}

#[tokio::test]
async fn h10_unknown_current_usage_read_preserves_refusal_without_a_second_query() {
    let hub = hub().await;
    let message = "Current container inventory is unavailable.";
    for _ in 0..2 {
        hub.answer(READ, refusal("UNAVAILABLE", message));
    }
    let result = cli(&hub, true).await;
    assert_ne!(result.code, 0, "{result:?}");
    assert!(result.stdout.is_empty(), "{result:?}");
    assert_eq!(result.error()["message"], message);

    let (mut session, _) = Desk::new().start(&hub, API_KEY, &[]).await;
    let answer = session.call(TOOL, usage_args()).await;
    assert_eq!(answer["isError"], true, "{answer}");
    assert!(answer.to_string().contains(message));
    assert!(answer["structuredContent"].is_null());
    session.finish().await;
    assert_reads(&hub, 2);
}

fn assert_reads(hub: &FakeHub, expected: usize) {
    let mut count = 0;
    for request in hub.seen() {
        match request.operation.as_str() {
            "Me" | "KeyPermissions" => {}
            READ => {
                count += 1;
                assert_eq!(request.variables, json!({ "deviceId": DEVICE }));
                assert_selection(&request.query);
            }
            other => panic!("Unexpected Hub operation {other}"),
        }
    }
    assert_eq!(count, expected);
}

fn assert_selection(source: &str) {
    let document = graphql_parser::parse_query::<String>(source).expect("valid GraphQL");
    let [Definition::Operation(OperationDefinition::Query(query))] =
        document.definitions.as_slice()
    else {
        panic!("expected a single read query");
    };
    assert_eq!(query.name.as_deref(), Some(READ));
    let [Selection::Field(root)] = query.selection_set.items.as_slice() else {
        panic!("expected a single inventory root");
    };
    assert_eq!(root.name, "containers");
    assert_eq!(
        root.arguments,
        [(
            "deviceId".to_owned(),
            Input::Variable("deviceId".to_owned())
        )]
    );
    let [id, name, usage] = root.selection_set.items.as_slice() else {
        panic!("expected only identity and current usage");
    };
    assert_eq!(field(id, "id").selection_set.items.as_slice(), &[]);
    assert_eq!(field(name, "name").selection_set.items.as_slice(), &[]);
    let usage = field(usage, "use");
    assert_eq!(usage.alias.as_deref(), Some("usage"));
    let [cpu, memory, limit, at] = usage.selection_set.items.as_slice() else {
        panic!("expected only the fixed usage projection");
    };
    for (child, expected) in [
        (cpu, "cpuPercent"),
        (memory, "memoryBytes"),
        (limit, "memoryLimitBytes"),
        (at, "at"),
    ] {
        assert_eq!(field(child, expected).selection_set.items.as_slice(), &[]);
    }
}

fn field<'a, 'b>(selection: &'a Selection<'b, String>, expected: &str) -> &'a Field<'b, String> {
    let Selection::Field(field) = selection else {
        panic!("expected a scalar or object field");
    };
    assert_eq!(field.name, expected);
    field
}
