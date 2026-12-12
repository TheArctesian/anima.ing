//! H108: route list and inspection carry the same proof and counters through CLI and MCP.

mod check_request;

use graphql_parser::query::{Definition, OperationDefinition, Selection, Value as GraphqlValue};
use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data, refusal};
use crate::kit::{Anima, Outcome};
use crate::mcp::session::{API_KEY, Desk, hub};

const LIST: &str = "anima_route_list";
const GET: &str = "anima_route_get";
const DENIED: &str = "This token cannot read the selected route.";

fn fixture() -> Value {
    serde_json::from_str(include_str!("routes.json")).expect("the shared synthetic route fixture")
}

async fn run(hub: &FakeHub, words: &[&str]) -> Outcome {
    let args: Vec<_> = ["route"]
        .into_iter()
        .chain(words.iter().copied())
        .chain(["--hub", &hub.origin])
        .collect();
    Anima::new().with("ANIMA_TOKEN", API_KEY).run(&args).await
}

fn structured(answer: &Value) -> &Value {
    assert_eq!(answer["isError"], false, "{answer}");
    &answer["structuredContent"]
}

#[tokio::test]
async fn h108_route_inventory_agrees_on_proof_loss_expiry_and_observed_traffic() {
    let case = fixture();
    let routes = case["routes"].as_array().expect("observed routes");
    let expired = &routes[0];
    let id = expired["id"].as_str().expect("route id");
    let application = expired["applicationId"].as_str().expect("app id");
    let hub = hub().await;
    hub.answer("RouteList", data(json!({ "applicationRoutes": routes })));
    hub.answer("RouteShow", data(json!({ "applicationRoute": expired })));
    let list = run(&hub, &["list", "--application", application, "--json"]).await;
    assert_eq!(list.code, 0, "{list:?}");
    assert_eq!(list.json(), case["routes"]);
    let detail = run(&hub, &["show", id, "--json"]).await;
    assert_eq!(detail.code, 0, "{detail:?}");
    assert_eq!(detail.json(), *expired);
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let listing = session
        .call(LIST, json!({"application": application}))
        .await;
    assert_eq!(structured(&listing)["routes"], list.json());
    let getting = session.call(GET, json!({"id": id})).await;
    assert_eq!(structured(&getting)["route"], detail.json());
    session.finish().await;
    let reads = hub.seen();
    let expected = [
        "RouteList",
        "RouteShow",
        "Me",
        "KeyPermissions",
        "RouteList",
        "RouteShow",
    ];
    assert_eq!(
        reads
            .iter()
            .map(|read| read.operation.as_str())
            .collect::<Vec<_>>(),
        expected
    );
    for read in reads
        .iter()
        .filter(|read| !matches!(read.operation.as_str(), "Me" | "KeyPermissions"))
    {
        if read.operation == "RouteList" {
            assert_eq!(read.variables, json!({"applicationId": application}));
            selection(&read.query, "applicationRoutes", "applicationId", expired);
        } else {
            assert_eq!(read.variables, json!({"id": id}));
            selection(&read.query, "applicationRoute", "id", expired);
        }
    }
}

fn selection(source: &str, root_name: &str, argument: &str, expected: &Value) {
    let document = graphql_parser::parse_query::<String>(source).expect("a GraphQL query");
    let [Definition::Operation(OperationDefinition::Query(query))] =
        document.definitions.as_slice()
    else {
        panic!("one exact route query");
    };
    let [Selection::Field(root)] = query.selection_set.items.as_slice() else {
        panic!("one allowed public root");
    };
    assert_eq!(root.name, root_name);
    assert_eq!(
        root.arguments,
        [(
            argument.to_owned(),
            GraphqlValue::Variable(argument.to_owned())
        )]
    );
    let mut selected: Vec<_> = root
        .selection_set
        .items
        .iter()
        .map(|field| match field {
            Selection::Field(field) if field.selection_set.items.is_empty() => field.name.as_str(),
            _ => panic!("route inspection selects scalar fields only"),
        })
        .collect();
    selected.sort_unstable();
    let mut expected: Vec<_> = expected
        .as_object()
        .expect("route fields")
        .keys()
        .map(String::as_str)
        .collect();
    expected.sort_unstable();
    assert_eq!(selected, expected);
}

#[tokio::test]
async fn h108_route_detail_keeps_dns_and_destination_case_and_surfaces_a_refusal() {
    let case = fixture();
    let redirect = &case["routes"][1];
    let id = redirect["id"].as_str().expect("redirect id");
    let hub = hub().await;
    hub.answer("RouteShow", data(json!({ "applicationRoute": redirect })))
        .answer("RouteShow", refusal("FORBIDDEN", DENIED));
    let shown = run(&hub, &["show", id]).await;
    assert_eq!(shown.code, 0, "{shown:?}");
    for field in ["proofRecordValue", "redirectTo"] {
        assert!(
            shown
                .stdout
                .contains(redirect[field].as_str().expect("field value")),
            "{}",
            shown.stdout
        );
    }
    assert!(
        shown.stdout.contains("waits for certificate"),
        "{}",
        shown.stdout
    );
    let denied = run(&hub, &["show", id, "--json"]).await;
    assert_eq!(denied.error()["code"], "FORBIDDEN");
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let response = session.call(GET, json!({"id": id})).await;
    assert_eq!(response["isError"], true, "{response}");
    assert!(response["structuredContent"].is_null());
    let message = response["content"][0]["text"].as_str().expect("refusal");
    assert!(
        message.contains("The hub refused: this API key may not do this."),
        "{message}"
    );
    assert!(!message.contains(DENIED));
    session.finish().await;
}

#[tokio::test]
async fn h111_agent_diagnosis_reuses_saved_exact_route_evidence_without_a_dns_check() {
    let mut pending = fixture()["routes"][0].clone();
    pending["proof"] = json!("WAITING");
    pending["checkedAt"] = Value::Null;
    pending["failedReads"] = json!(0);
    let id = pending["id"].as_str().expect("route id");
    let hub = hub().await;
    hub.answer("RouteShow", data(json!({ "applicationRoute": pending })));
    let read = run(&hub, &["show", id, "--diagnose", "--json"]).await;
    assert_eq!(read.code, 0, "{read:?}");
    assert_eq!(
        read.json()["diagnosis"],
        json!({
            "dns": "NOT_CHECKED", "nextBlocker": "PROOF"
        })
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let reply = session
        .call(GET, json!({ "id": id, "diagnose": true }))
        .await;
    assert_eq!(*structured(&reply), read.json());
    session.finish().await;
    for read in hub.seen() {
        if matches!(read.operation.as_str(), "Me" | "KeyPermissions") {
            continue;
        }
        assert_eq!(read.operation, "RouteShow");
        assert_eq!(read.variables, json!({ "id": id }));
    }
}

#[tokio::test]
async fn h110_diagnosis_describes_redirect_and_stream_without_more_hub_authority() {
    let case = fixture();
    let hub = hub().await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let cases = [
        (&case["routes"][1], "fixed destination"),
        (&case["routes"][2], "forwards TCP"),
    ];
    // The last scripted reply stays available for subsequent reads of the operation.
    for (route, _) in cases {
        for _ in 0..2 {
            hub.answer("RouteShow", data(json!({ "applicationRoute": route })));
        }
    }
    let mut requested = Vec::new();
    for (route, phrase) in cases {
        let id = route["id"].as_str().expect("route id");
        requested.push(id);
        let cli = run(&hub, &["show", id, "--diagnose", "--json"]).await;
        assert_eq!(cli.code, 0, "{cli:?}");
        let diagnosis = cli.json();
        assert_eq!(diagnosis["route"]["id"], id, "{diagnosis}");
        assert!(
            diagnosis["diagnosis"]["transportNote"]
                .as_str()
                .is_some_and(|note| note.contains(phrase)),
            "{id} must explain {phrase}: {diagnosis}"
        );
        let mcp = session
            .call(GET, json!({ "id": id, "diagnose": true }))
            .await;
        assert_eq!(*structured(&mcp), diagnosis);
    }
    session.finish().await;
    let reads: Vec<_> = hub
        .seen()
        .into_iter()
        .filter(|call| !matches!(call.operation.as_str(), "Me" | "KeyPermissions"))
        .collect();
    assert_eq!(reads.len(), requested.len() * 2);
    for (read, id) in reads.iter().zip(requested.iter().flat_map(|id| [id, id])) {
        assert_eq!(read.operation, "RouteShow");
        assert_eq!(read.variables, json!({ "id": id }));
    }
}

mod remove;
