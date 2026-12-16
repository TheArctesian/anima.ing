//! H82 reads the existing protected root without selecting operator names or output.

mod back;

use graphql_parser::query::{Definition, OperationDefinition, Selection, Value as Input};
use serde_json::{Value, json};

use crate::kit::{
    Anima, Outcome,
    fake_hub::{FakeHub, data, refusal},
};
use crate::mcp::session::{API_KEY, Desk, LOGIN_TOKEN, hub_holding};

const APPLICATION: &str = "0190a000-0000-7000-8002-000000000011";
const FIRST: &str = "0190a000-0000-7000-8002-000000000022";
const SECOND: &str = "0190a000-0000-7000-8002-000000000021";
const CURSOR: &str = "2026-12-11T12:00:00+00:00/0190a000-0000-7000-8002-000000000022";
const ACTOR: &str = "synthetic-history-actor-canary";
const LOG: &str = "synthetic-history-log-canary";

fn page(
    id: &str,
    kind: &str,
    (state, reason): (&str, Option<&str>),
    cursor: Option<&str>,
) -> Value {
    data(json!({"applicationWork":{
        "nodes":[{
            "id":id, "kind":kind, "state":state, "reason":reason,
            "queuedAt":"2026-12-11T12:00:00Z", "endedAt":"2026-12-11T12:00:45Z",
            "actorName":ACTOR, "log":LOG
        }],
        "pageInfo":{"hasNextPage":cursor.is_some(),"endCursor":cursor}
    }}))
}

async fn cli(hub: &FakeHub, token: &str, flags: &[&str]) -> Outcome {
    let mut args = vec![
        "application",
        "history",
        APPLICATION,
        "--json",
        "--hub",
        &hub.origin,
    ];
    args.extend_from_slice(flags);
    Anima::new().with("ANIMA_TOKEN", token).run(&args).await
}

fn assert_projection(query: &str) {
    let document = graphql_parser::parse_query::<String>(query).expect("GraphQL");
    let [Definition::Operation(OperationDefinition::Query(operation))] =
        document.definitions.as_slice()
    else {
        panic!("history sends one query");
    };
    let [Selection::Field(root)] = operation.selection_set.items.as_slice() else {
        panic!("history selects one root");
    };
    assert_eq!(root.name, "applicationWork");
    let mut arguments = ["applicationId", "first", "after"]
        .map(|name| (name.to_owned(), Input::Variable(name.to_owned())))
        .to_vec();
    arguments.push(("includeBack".to_owned(), Input::Boolean(true)));
    assert_eq!(root.arguments, arguments);
    let [Selection::Field(nodes), Selection::Field(page)] = root.selection_set.items.as_slice()
    else {
        panic!("history selects nodes and pagination");
    };
    assert_eq!(nodes.name, "nodes");
    assert_eq!(page.name, "pageInfo");
    let fields: Vec<_> = nodes
        .selection_set
        .items
        .iter()
        .map(|item| {
            let Selection::Field(field) = item else {
                panic!("explicit field")
            };
            field.name.as_str()
        })
        .collect();
    assert_eq!(
        fields,
        ["id", "kind", "state", "reason", "queuedAt", "endedAt"]
    );
}

#[tokio::test]
async fn h82_cli_reads_exact_paginated_history_without_actor_or_log_selection() {
    let first = FakeHub::start().await;
    first.answer(
        "ApplicationHistory",
        page(
            FIRST,
            "UPDATE",
            ("FAILED", Some("limit_disk")),
            Some(CURSOR),
        ),
    );
    let latest = cli(&first, LOGIN_TOKEN, &["--limit", "1"]).await;
    assert_eq!(latest.code, 0, "{latest:?}");
    let answer = latest.json();
    assert_eq!(answer["applicationId"], APPLICATION);
    assert_eq!(answer["nodes"][0]["id"], FIRST);
    assert_eq!(answer["nodes"][0]["kind"], "UPDATE");
    assert_eq!(answer["nodes"][0]["state"], "FAILED");
    assert_eq!(answer["nodes"][0]["reason"], "limit_disk");
    assert_eq!(answer["nodes"][0]["queuedAt"], "2026-12-11T12:00:00Z");
    assert_eq!(answer["nodes"][0]["endedAt"], "2026-12-11T12:00:45Z");
    assert_eq!(answer["pageInfo"]["endCursor"], CURSOR);
    assert!(!latest.stdout.contains(ACTOR) && !latest.stdout.contains(LOG));
    let calls = first.seen();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].variables,
        json!({"applicationId":APPLICATION,"first":1,"after":null})
    );
    assert_projection(&calls[0].query);

    let second = FakeHub::start().await;
    second.answer(
        "ApplicationHistory",
        page(SECOND, "INSTALL", ("DONE", None), None),
    );
    let older = cli(&second, LOGIN_TOKEN, &["--limit", "1", "--after", CURSOR]).await;
    assert_eq!(older.code, 0, "{older:?}");
    let answer = older.json();
    assert_eq!(answer["nodes"][0]["id"], SECOND);
    assert_eq!(answer["pageInfo"]["hasNextPage"], false);
    let calls = second.seen();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].variables,
        json!({"applicationId":APPLICATION,"first":1,"after":CURSOR})
    );
    assert_projection(&calls[0].query);
}

#[tokio::test]
async fn h82_cli_keeps_the_hub_api_key_refusal_with_no_fallback() {
    let hub = FakeHub::start().await;
    hub.answer(
        "ApplicationHistory",
        refusal("FORBIDDEN", "Application history needs operator sign-in."),
    );
    let denied = cli(&hub, API_KEY, &[]).await;
    assert_eq!(denied.code, 5, "{denied:?}");
    assert!(!denied.stdout.contains(ACTOR) && !denied.stdout.contains(LOG));
    let calls = hub.seen();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].operation, "ApplicationHistory");
    assert_projection(&calls[0].query);
}

#[tokio::test]
async fn h82_an_unmanaged_selection_cannot_open_history() {
    let hub = FakeHub::start().await;
    let invalid = Anima::new()
        .with("ANIMA_TOKEN", LOGIN_TOKEN)
        .run(&[
            "application",
            "history",
            "project:orchard",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_ne!(invalid.code, 0, "{invalid:?}");
    assert_eq!(hub.seen().len(), 0);
}

#[tokio::test]
async fn h82_scoped_cli_and_mcp_select_the_same_page_without_fallback() {
    const DEVICE: &str = "0190a000-0000-7000-8002-000000000101";
    const SCOPED: &str = "anima_application_history";
    let hub = hub_holding(json!(["APPLICATION_HISTORY"])).await;
    hub.answer(
        "ApplicationHistorySummary",
        data(json!({"applicationHistorySummary":{
            "nodes":[{
                "id":"ah82_synthetic", "kind":"BACK", "state":"FAILED", "reason":"limit_disk",
                "queuedAt":"2026-12-11T12:00:00Z", "endedAt":"2026-12-11T12:00:45Z",
                "actorName":ACTOR, "log":LOG
            }],
            "pageInfo":{"endCursor":null,"hasNextPage":false}
        }})),
    );
    let flags = [
        "--device",
        DEVICE,
        "--limit",
        "1",
        "--after",
        "opaque-cursor",
    ];
    let output = cli(&hub, API_KEY, &flags).await;
    assert_eq!(output.code, 0, "{output:?}");
    assert!(!output.stdout.contains(ACTOR) && !output.stdout.contains(LOG));
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--read-only"]).await;
    assert!(session.tool_names().await.iter().any(|tool| tool == SCOPED));
    let result = session
        .call(
            SCOPED,
            json!({"applicationId":APPLICATION,"deviceId":DEVICE,"first":1,"after":"opaque-cursor"}),
        )
        .await;
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(result["structuredContent"], output.json());
    assert_eq!(output.json()["history"]["nodes"][0]["kind"], "BACK");
    session.finish().await;
    let calls = hub.seen();
    let history: Vec<_> = calls
        .iter()
        .filter(|call| call.operation == "ApplicationHistorySummary")
        .collect();
    assert_eq!(history.len(), 2);
    for call in history {
        assert_eq!(
            call.variables,
            json!({
                "applicationId":APPLICATION,"deviceId":DEVICE,"first":1,"after":"opaque-cursor"
            })
        );
        assert!(call.query.contains("includeBack: true"));
        assert!(!call.query.contains("actorName") && !call.query.contains("applicationWork"));
    }
}
