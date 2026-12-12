//! `anima containers adopted`: what an update does is shown and confirmed before each `up`
//! (HOST-031, R-232, K10 Section 6.4.7, CMD-024).

use serde_json::{Value, json};

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data};

use super::{DEVICE, TOKEN};

const UPDATE_SENTENCE: &str = "An update gets the newest images";

fn queued(action: &str, pull: bool) -> Value {
    data(json!({ "queueAdoptedApply": {
        "id": "0190a000-0000-7000-8008-000000000002", "deviceId": DEVICE, "project": "paper",
        "action": action, "pull": pull, "state": "QUEUED", "reason": null, "health": null } }))
}

async fn anima(hub: &FakeHub, args: &[&str]) -> crate::kit::Outcome {
    let mut all = vec!["containers", "adopted", DEVICE, "paper"];
    all.extend(args);
    all.extend(["--hub", &hub.origin]);
    Anima::new().with("ANIMA_TOKEN", TOKEN).run(&all).await
}

#[tokio::test]
async fn host_031_an_update_says_what_it_does_and_needs_yes_before_it_is_queued() {
    let hub = FakeHub::start().await;
    let run = anima(&hub, &["up", "--pull"]).await;
    assert_eq!(run.code, 2, "{run:?}");
    assert!(run.stderr.contains(UPDATE_SENTENCE), "{}", run.stderr);
    assert!(hub.seen().is_empty());

    hub.answer("QueueAdoptedApply", queued("UP", true));
    let run = anima(&hub, &["up", "--pull", "--yes"]).await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stderr.contains(UPDATE_SENTENCE), "{}", run.stderr);
    assert!(run.stderr.contains("no registry login"), "{}", run.stderr);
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
    let run = anima(&hub, &["stop"]).await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(!run.stderr.contains(UPDATE_SENTENCE), "{}", run.stderr);
    assert_eq!(hub.seen()[0].variables["input"]["action"], "STOP");
}

#[tokio::test]
async fn host_031_pull_without_up_is_refused_before_the_hub_is_asked() {
    let hub = FakeHub::start().await;
    let run = anima(&hub, &["restart", "--pull", "--yes"]).await;
    assert_ne!(run.code, 0, "{run:?}");
    assert!(run.stderr.contains("--pull"), "{}", run.stderr);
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

async fn read_status(hub: &FakeHub, json: bool) -> crate::kit::Outcome {
    let mut arguments = vec![
        "containers",
        "adopted-status",
        RECEIPT,
        "--hub",
        &hub.origin,
    ];
    if json {
        arguments.push("--json");
    }
    Anima::new()
        .with("ANIMA_TOKEN", TOKEN)
        .run(&arguments)
        .await
}

#[tokio::test]
async fn h90_stop_finishing_is_an_exact_read_and_does_not_claim_health() {
    use crate::mcp::session::{API_KEY, Desk, hub};

    let hub = hub().await;
    hub.answer("AdoptedApplyStatus", finishing(RECEIPT));
    let terminal = read_status(&hub, false).await;
    assert_eq!(terminal.code, 0, "{terminal:?}");
    assert!(
        terminal
            .stdout
            .contains("Confirming that the stack stopped.")
    );
    let structured = read_status(&hub, true).await;
    assert_eq!(structured.code, 0, "{structured:?}");
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let mcp = session
        .call("anima_adopted_apply_status", json!({"id": RECEIPT}))
        .await;
    assert_eq!(mcp["isError"], false, "{mcp}");
    let answer = &mcp["structuredContent"]["request"];
    assert_eq!(answer, &structured.json());
    assert_eq!(answer["id"], RECEIPT);
    assert_eq!(answer["deviceId"], DEVICE);
    assert_eq!(answer["project"], "paper");
    assert_eq!(answer["health"], Value::Null);
    session.finish().await;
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
    let terminal = read_status(&hub, true).await;
    assert_eq!(terminal.code, 3, "{terminal:?}");
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let result = session
        .call("anima_adopted_apply_status", json!({"id": RECEIPT}))
        .await;
    assert_eq!(result["isError"], true, "{result}");
    session.finish().await;
    assert!(
        hub.seen()
            .iter()
            .filter(|read| read.operation == "AdoptedApplyStatus")
            .all(|read| read.variables["id"] == RECEIPT)
    );
}
