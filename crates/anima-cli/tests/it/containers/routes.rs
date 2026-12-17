//! H108: route list and inspection carry the same proof and counters through CLI and MCP.

mod check_request;

use graphql_parser::query::Selection;
use serde_json::{Value, json};

use super::selection;
use crate::kit::Outcome;
use crate::kit::fake_hub::{FakeHub, data, refusal};
use crate::mcp::session::{API_KEY, Desk, after_sign_in, hub};

const LIST: &str = "anima_route_list";
const GET: &str = "anima_route_get";
const DENIED: &str = "This token cannot read the selected route.";

fn fixture() -> Value {
    serde_json::from_str(include_str!("routes.json")).expect("the shared synthetic route fixture")
}

async fn run(hub: &FakeHub, line: &str) -> Outcome {
    hub.operator(API_KEY).run(&format!("route {line}")).await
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
    let list = run(&hub, &format!("list --application {application} --json")).await;
    assert_eq!(list.succeeds().json(), case["routes"]);
    let detail = run(&hub, &format!("show {id} --json")).await;
    detail.succeeds();
    assert_eq!(detail.json(), *expired);
    let mut session = Desk::new().open(&hub, API_KEY, &[]).await;
    let listing = session
        .tool(LIST, json!({"application": application}))
        .await;
    assert_eq!(listing["routes"], list.json());
    let getting = session.tool(GET, json!({"id": id})).await;
    assert_eq!(getting["route"], detail.json());
    session.end(API_KEY).await;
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
    for read in after_sign_in(&hub) {
        if read.operation == "RouteList" {
            assert_eq!(read.variables, json!({"applicationId": application}));
            assert_selects_every_field_of(
                &read.query,
                "applicationRoutes",
                "applicationId",
                expired,
            );
        } else {
            assert_eq!(read.variables, json!({"id": id}));
            assert_selects_every_field_of(&read.query, "applicationRoute", "id", expired);
        }
    }
}

fn assert_selects_every_field_of(query: &str, root: &str, argument: &str, expected: &Value) {
    let root = selection::root(query, root, &[argument]);
    let mut selected = selection::children(&root);
    assert!(
        root.selection_set.items.iter().all(|field| matches!(
            field,
            Selection::Field(field) if field.selection_set.items.is_empty()
        )),
        "route inspection selects scalar fields only"
    );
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
    let shown = run(&hub, &format!("show {id}")).await;
    shown.succeeds();
    for field in ["proofRecordValue", "redirectTo"] {
        assert!(
            shown
                .stdout
                .contains(redirect[field].as_str().expect("field value")),
            "{}",
            shown.stdout
        );
    }
    shown.prints(&["waits for certificate"]);
    let denied = run(&hub, &format!("show {id} --json")).await;
    assert_eq!(denied.error()["code"], "FORBIDDEN");
    let mut session = Desk::new().open(&hub, API_KEY, &[]).await;
    let response = session.refused(GET, json!({"id": id})).await;
    assert!(response["structuredContent"].is_null());
    let message = response["content"][0]["text"].as_str().expect("refusal");
    assert!(
        message.contains("The hub refused: this API key may not do this."),
        "{message}"
    );
    assert!(!message.contains(DENIED));
    session.end(API_KEY).await;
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
    let read = run(&hub, &format!("show {id} --diagnose --json")).await;
    read.succeeds();
    assert_eq!(
        read.json()["diagnosis"],
        json!({
            "dns": "NOT_CHECKED", "nextBlocker": "PROOF"
        })
    );
    let mut session = Desk::new().open(&hub, API_KEY, &[]).await;
    let reply = session
        .tool(GET, json!({ "id": id, "diagnose": true }))
        .await;
    assert_eq!(reply, read.json());
    session.end(API_KEY).await;
    for read in after_sign_in(&hub) {
        assert_eq!(read.operation, "RouteShow");
        assert_eq!(read.variables, json!({ "id": id }));
    }
}

#[tokio::test]
async fn h110_diagnosis_describes_redirect_and_stream_without_more_hub_authority() {
    let case = fixture();
    let hub = hub().await;
    let mut session = Desk::new().open(&hub, API_KEY, &[]).await;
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
        let cli = run(&hub, &format!("show {id} --diagnose --json")).await;
        cli.succeeds();
        let diagnosis = cli.json();
        assert_eq!(diagnosis["route"]["id"], id, "{diagnosis}");
        assert!(
            diagnosis["diagnosis"]["transportNote"]
                .as_str()
                .is_some_and(|note| note.contains(phrase)),
            "{id} must explain {phrase}: {diagnosis}"
        );
        let mcp = session
            .tool(GET, json!({ "id": id, "diagnose": true }))
            .await;
        assert_eq!(mcp, diagnosis);
    }
    session.end(API_KEY).await;
    let reads = after_sign_in(&hub);
    assert_eq!(reads.len(), requested.len() * 2);
    for (read, id) in reads.iter().zip(requested.iter().flat_map(|id| [id, id])) {
        assert_eq!(read.operation, "RouteShow");
        assert_eq!(read.variables, json!({ "id": id }));
    }
}

mod remove;
