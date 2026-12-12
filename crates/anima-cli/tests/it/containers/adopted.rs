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
