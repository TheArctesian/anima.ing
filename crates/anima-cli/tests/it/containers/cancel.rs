//! `anima containers cancel` and the step of an apply in `anima containers applies` (tasks H322
//! and H323; HOST-070, HOST-071; K10 Section 6.4.6).

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data};

use super::{DEVICE, anima};

const APPLY: &str = "0190a000-0000-7000-8008-000000000322";
const APPLICATION: &str = "0190a000-0000-7000-8009-000000000322";

fn apply(state: &str, step: Option<&str>, cancel: Option<&str>) -> Value {
    json!({ "id": APPLY, "applicationId": APPLICATION, "deviceId": DEVICE, "state": state,
            "reason": null, "step": step, "cancellable": cancel.is_none(), "cancel": cancel })
}

#[tokio::test]
async fn host_070_cancel_sends_the_apply_and_says_that_nothing_changed() {
    let hub = FakeHub::start().await;
    hub.answer(
        "CancelApplicationApply",
        data(json!({ "cancelApplicationApply": {
            "apply": apply("stopped", Some("stage"), Some("CANCELLED")), "refusal": null } })),
    );
    let run = anima(&hub, &format!("cancel {APPLY}")).await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stdout.contains("nothing changed"), "{}", run.stdout);
    let sent = hub.seen().pop().expect("a cancel");
    assert_eq!(sent.variables["id"], APPLY);
}

#[tokio::test]
async fn host_070_a_cancel_after_the_start_is_refused_with_its_reason() {
    let hub = FakeHub::start().await;
    hub.answer(
        "CancelApplicationApply",
        data(json!({ "cancelApplicationApply": {
            "apply": apply("running", Some("start"), None), "refusal": "PROJECT_STOPPED" } })),
    );
    let run = anima(&hub, &format!("cancel {APPLY}")).await;
    assert_ne!(run.code, 0, "{run:?}");
    assert!(
        run.stderr.contains("the new version is already starting"),
        "{}",
        run.stderr
    );
    let other = FakeHub::start().await;
    other.answer(
        "CancelApplicationApply",
        data(json!({ "cancelApplicationApply": null })),
    );
    let unknown = anima(&other, &format!("cancel {APPLY}")).await;
    assert_ne!(unknown.code, 0, "{unknown:?}");
    assert!(
        unknown.stderr.contains("No Compose apply has that ID"),
        "{}",
        unknown.stderr
    );
    let older = FakeHub::start().await;
    older.answer(
        "CancelApplicationApply",
        data(json!({ "cancelApplicationApply": {
            "apply": apply("preparing", Some("stage"), None), "refusal": "NOT_CANCELLABLE" } })),
    );
    let run = anima(&older, &format!("cancel {APPLY}")).await;
    assert_ne!(run.code, 0, "{run:?}");
    assert!(run.stderr.contains("too old to cancel"), "{}", run.stderr);
}

#[tokio::test]
async fn host_071_applies_shows_the_step_of_each_apply() {
    let hub = FakeHub::start().await;
    let mut pulling = apply("running", Some("pull_and_start"), None);
    pulling["health"] = Value::Null;
    pulling["queuedAt"] = json!("2026-12-20T10:00:00Z");
    hub.answer(
        "ApplicationApplies",
        data(json!({ "applicationApplies": [pulling] })),
    );
    let run = anima(&hub, &format!("applies {DEVICE}")).await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stdout.contains("STEP"), "{}", run.stdout);
    assert!(run.stdout.contains("pull_and_start"), "{}", run.stdout);
}
