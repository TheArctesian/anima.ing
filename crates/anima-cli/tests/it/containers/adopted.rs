//! `anima containers adopted`: what an update does is shown and confirmed before each `up`
//! (HOST-031, R-232, K10 Section 6.4.7, CMD-024).

use serde_json::{Value, json};

use crate::kit::Outcome;
use crate::kit::fake_hub::{FakeHub, data};

use super::{DEVICE, TOKEN};

const UPDATE_SENTENCE: &str = "An update gets the newest images";

fn queued(action: &str, pull: bool) -> Value {
    data(json!({ "queueAdoptedApply": {
        "id": "0190a000-0000-7000-8008-000000000002", "deviceId": DEVICE, "project": "paper",
        "action": action, "pull": pull, "state": "QUEUED", "reason": null, "health": null } }))
}

async fn anima(hub: &FakeHub, args: &str) -> Outcome {
    hub.operator(TOKEN)
        .run(&format!("containers adopted {DEVICE} paper {args}"))
        .await
}

#[tokio::test]
async fn host_031_an_update_says_what_it_does_and_needs_yes_before_it_is_queued() {
    let hub = FakeHub::start().await;
    let run = anima(&hub, "up --pull").await;
    run.exits(2).says(UPDATE_SENTENCE);
    assert!(hub.seen().is_empty());

    hub.answer("QueueAdoptedApply", queued("UP", true));
    let run = anima(&hub, "up --pull --yes").await;
    run.succeeds()
        .says(UPDATE_SENTENCE)
        .says("no registry login");
    let seen = hub.seen();
    let input = &seen[0].variables["input"];
    assert_eq!(input["action"], "UP");
    assert_eq!(input["pull"], true);
    assert_eq!(input["project"], "paper");
}

#[tokio::test]
async fn host_031_a_stop_is_queued_without_a_question() {
    let hub = FakeHub::start().await;
    hub.answer("QueueAdoptedApply", queued("STOP", false));
    let run = anima(&hub, "stop").await;
    run.succeeds();
    assert!(!run.stderr.contains(UPDATE_SENTENCE), "{}", run.stderr);
    assert_eq!(hub.seen()[0].variables["input"]["action"], "STOP");
}

#[tokio::test]
async fn host_031_pull_without_up_is_refused_before_the_hub_is_asked() {
    let hub = FakeHub::start().await;
    let run = anima(&hub, "restart --pull --yes").await;
    assert_ne!(run.code, 0, "{run:?}");
    run.says("--pull");
    assert!(hub.seen().is_empty());
}

const RECEIPT: &str = "0190a000-0000-7000-8008-000000000002";
const OTHER: &str = "0190a000-0000-7000-8008-000000000003";

fn finishing(id: &str) -> Value {
    data(json!({"adoptedApply": {
        "id": id, "deviceId": DEVICE, "project": "paper", "action": "STOP",
        "pull": false, "state": "finishing", "reason": null, "health": null,
    }}))
}

async fn read_status(hub: &FakeHub, flags: &str) -> Outcome {
    hub.operator(TOKEN)
        .run(&format!("containers adopted-status {RECEIPT} {flags}"))
        .await
}

#[tokio::test]
async fn h90_stop_finishing_is_an_exact_read_and_does_not_claim_health() {
    use crate::mcp::session::{API_KEY, Desk, hub};

    let hub = hub().await;
    hub.answer("AdoptedApplyStatus", finishing(RECEIPT));
    let terminal = read_status(&hub, "").await;
    terminal
        .succeeds()
        .prints(&["Confirming that the stack stopped."]);
    let structured = read_status(&hub, "--json").await;
    structured.succeeds();
    let mut session = Desk::new().open(&hub, API_KEY, &[]).await;
    let mcp = session
        .tool("anima_adopted_apply_status", json!({"id": RECEIPT}))
        .await;
    let answer = &mcp["request"];
    assert_eq!(answer, &structured.json());
    assert_eq!(answer["id"], RECEIPT);
    assert_eq!(answer["deviceId"], DEVICE);
    assert_eq!(answer["project"], "paper");
    assert_eq!(answer["health"], Value::Null);
    session.end(API_KEY).await;
    assert!(
        hub.seen()
            .iter()
            .all(|read| !read.query.contains("mutation"))
    );
}

#[tokio::test]
async fn h90_a_different_adopted_receipt_is_unavailable() {
    use crate::mcp::session::{API_KEY, Desk, hub};

    let hub = hub().await;
    hub.answer("AdoptedApplyStatus", finishing(OTHER));
    let terminal = read_status(&hub, "--json").await;
    terminal.exits(3);
    let mut session = Desk::new().open(&hub, API_KEY, &[]).await;
    session
        .refused("anima_adopted_apply_status", json!({"id": RECEIPT}))
        .await;
    session.end(API_KEY).await;
    assert!(
        hub.seen()
            .iter()
            .filter(|read| read.operation == "AdoptedApplyStatus")
            .all(|read| read.variables["id"] == RECEIPT)
    );
}
