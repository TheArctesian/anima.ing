//! H81. Follow the action receipt, then independently observe the selected container.

use graphql_parser::query::{Definition, OperationDefinition, Selection, Value as GraphqlValue};
use serde_json::{Value, json};

use super::{APP, DEVICE, containers, structured};
use crate::kit::fake_hub::{FakeHub, Seen, data};
use crate::kit::{Anima, Outcome};
use crate::mcp::session::{API_KEY, Desk, assert_protocol_only, hub};

const ACTION_ID: &str = "0190a000-0000-7000-8000-000000000022";
const QUEUE: &str = "anima_container_action";
const STATUS: &str = "anima_container_action_status";

fn status(state: &str) -> Value {
    json!({"id": ACTION_ID, "state": state, "reason": null})
}

fn seed(hub: &FakeHub) {
    let mut observed = containers();
    observed["containers"][0]["health"] = json!("UNHEALTHY");
    observed["containers"][0]["status"] = json!("Up 1 second (unhealthy)");
    hub.answer("ContainerList", data(containers()))
        .answer(
            "QueueContainerAction",
            data(json!({"queueContainerAction": status("queued")})),
        )
        .answer(
            "ContainerActionStatus",
            data(json!({"containerAction": status("done")})),
        )
        .answer("ContainerList", data(observed));
}

async fn command(hub: &FakeHub, args: &[&str]) -> Outcome {
    let options = ["--json", "--hub", &hub.origin];
    let args = [args, &options].concat();
    Anima::new().with("ANIMA_TOKEN", API_KEY).run(&args).await
}

fn output(result: &Outcome) -> Value {
    assert_eq!(result.code, 0, "{result:?}");
    serde_json::from_str(&result.stdout).expect("one JSON result")
}

fn assert_selection(request: &Seen, root_name: &str, variable: &str, required: &[&str]) {
    let document =
        graphql_parser::parse_query::<String>(&request.query).expect("a GraphQL document");
    let [Definition::Operation(operation)] = document.definitions.as_slice() else {
        panic!("expected one operation in {}", request.operation);
    };
    let fields = match operation {
        OperationDefinition::Mutation(mutation) if root_name == "queueContainerAction" => {
            &mutation.selection_set.items
        }
        OperationDefinition::Query(query) if root_name != "queueContainerAction" => {
            &query.selection_set.items
        }
        _ => panic!("unexpected operation kind for {}", request.operation),
    };
    let [Selection::Field(root)] = fields.as_slice() else {
        panic!("expected one root")
    };
    assert_eq!(root.name, root_name);
    assert_eq!(
        root.arguments,
        [(
            variable.to_owned(),
            GraphqlValue::Variable(variable.to_owned())
        )]
    );
    let selected: Vec<&str> = root
        .selection_set
        .items
        .iter()
        .map(|item| {
            let Selection::Field(field) = item else {
                panic!("expected a field selection")
            };
            field.name.as_str()
        })
        .collect();
    if root_name == "containers" {
        assert!(
            required.iter().all(|field| selected.contains(field)),
            "{selected:?}"
        );
    } else {
        assert_eq!(selected, required);
    }
}

fn assert_action_trace(hub: &FakeHub, startup: &[&str]) {
    let seen = hub.seen();
    let (setup, flow) = seen.split_at(startup.len());
    assert_eq!(
        setup
            .iter()
            .map(|request| request.operation.as_str())
            .collect::<Vec<_>>(),
        startup
    );
    let [resolve, queued, checked, health] = flow else {
        panic!("only one action and its reads: {flow:?}")
    };
    assert_eq!(resolve.operation, "ContainerList");
    assert_eq!(resolve.variables, json!({"deviceId": DEVICE}));
    assert_selection(resolve, "containers", "deviceId", &["id", "name"]);
    assert_eq!(queued.operation, "QueueContainerAction");
    assert_eq!(
        queued.variables,
        json!({"input": {"deviceId": DEVICE, "containerId": APP, "action": "RESTART"}})
    );
    assert_selection(
        queued,
        "queueContainerAction",
        "input",
        &["id", "state", "reason"],
    );
    assert_eq!(checked.operation, "ContainerActionStatus");
    assert_eq!(checked.variables, json!({"id": ACTION_ID}));
    assert_selection(checked, "containerAction", "id", &["id", "state", "reason"]);
    assert_eq!(health.operation, "ContainerList");
    assert_eq!(health.variables, json!({"deviceId": DEVICE}));
    assert_selection(health, "containers", "deviceId", &["id", "health"]);
}

#[tokio::test]
async fn h81_cli_action_receipt_and_current_health_are_separate_observations() {
    let hub = FakeHub::start().await;
    seed(&hub);
    let queued = command(&hub, &["containers", "restart", DEVICE, "dawarich_app"]).await;
    assert_eq!(output(&queued), status("queued"));
    let checked = command(&hub, &["containers", "action-status", ACTION_ID]).await;
    assert_eq!(output(&checked), status("done"));
    let health = output(&command(&hub, &["containers", "list", DEVICE]).await);
    assert_eq!(health[0]["id"], APP);
    assert_eq!(health[0]["health"], "UNHEALTHY");
    assert_action_trace(&hub, &[]);
}

#[tokio::test]
async fn h81_mcp_action_receipt_and_current_health_are_separate_observations() {
    let hub = hub().await;
    seed(&hub);
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--allow-write"]).await;
    let queued = session
        .call(
            QUEUE,
            json!({"device": DEVICE, "container": "dawarich_app", "action": "restart"}),
        )
        .await;
    assert_eq!(structured(&queued)["action"], status("queued"));
    let checked = session.call(STATUS, json!({"id": ACTION_ID})).await;
    assert_eq!(structured(&checked)["action"], status("done"));
    let response = session
        .call("anima_container_list", json!({"device": DEVICE}))
        .await;
    let health = &structured(&response)["containers"][0];
    assert_eq!(health["id"], APP);
    assert_eq!(health["health"], "UNHEALTHY");
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
    assert_action_trace(&hub, &["Me", "KeyPermissions"]);
}

#[tokio::test]
async fn h81_ambiguous_container_id_never_queues_a_cli_action() {
    let hub = FakeHub::start().await;
    let mut observed = containers();
    observed["containers"][1]["id"] = json!(format!("{}{}", &APP[..12], "b".repeat(52)));
    hub.answer("ContainerList", data(observed));
    let result = command(&hub, &["containers", "stop", DEVICE, &APP[..12]]).await;
    assert_ne!(result.code, 0);
    assert!(
        result.stderr.contains("More than one container matches"),
        "{result:?}"
    );
    let seen = hub.seen();
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert_eq!(seen[0].operation, "ContainerList");
}
