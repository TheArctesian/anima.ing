//! OD-W72, CMD-030: `anima update plan` prints the steps that the hub plans for a start, the
//! machines left out, and why a start would be refused.

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data};

const TOKEN: &str = "login-token-for-update-tests";
const FIRST: &str = "0190a000-0000-7000-8002-000000000003";

fn machine(id: &str, name: &str, connected: bool, hub_computer: bool) -> Value {
    json!({ "deviceId": id, "deviceName": name, "connected": connected,
            "hubComputer": hub_computer })
}

fn plan(refusal: &str) -> Value {
    let refusal = if refusal.is_empty() {
        Value::Null
    } else {
        json!(refusal)
    };
    data(json!({ "rolloutPlan": {
        "version": "0.3.0",
        "refusal": refusal,
        "steps": [
            { "machines": [machine(FIRST, "ollama", true, false)] },
            { "machines": [machine("d2", "docker-host", true, false),
                           machine("d4", "home-assistant", false, false)] },
            { "machines": [machine("d1", "pve-01", true, true)] },
        ],
        "leftOut": [
            { "deviceId": "d5", "deviceName": "pihole", "reason": "HELD" },
            { "deviceId": "d7", "deviceName": "nas", "reason": "NO_RELEASE" },
        ],
    } }))
}

#[tokio::test]
async fn od_w72_update_plan_prints_each_step_the_hub_computer_last_and_the_machines_left_out() {
    let hub = FakeHub::start().await;
    hub.answer("UpdatePlan", plan(""));
    let run = hub
        .operator(TOKEN)
        .run(&format!("update plan 0.3.0 --first {FIRST}"))
        .await;
    run.succeeds().prints(&[
        "0.3.0",
        "Step 1",
        "ollama",
        "docker-host, home-assistant (not connected: it updates when it connects)",
        "Step 3",
        "pve-01 (the hub's computer)",
        "pihole: held by the operator",
        "nas: the hub holds no release of this version for its target",
    ]);
    assert!(!run.stdout.contains("refused"), "{}", run.stdout);
    assert_eq!(
        hub.sent("UpdatePlan"),
        json!({ "version": "0.3.0", "firstDeviceId": FIRST })
    );
}

#[tokio::test]
async fn od_w72_update_plan_says_why_a_start_would_be_refused_and_gives_json() {
    let hub = FakeHub::start().await;
    hub.answer("UpdatePlan", plan("FIRST_MACHINE"))
        .answer("UpdatePlan", plan("IN_PROGRESS"));
    let run = hub.operator(TOKEN).run("update plan 0.3.0").await;
    run.succeeds()
        .prints(&["refused: this machine cannot be first"]);
    assert_eq!(hub.sent("UpdatePlan")["firstDeviceId"], Value::Null);
    let run = hub.operator(TOKEN).run("update plan 0.3.0 --json").await;
    let json = run.succeeds().json();
    assert_eq!(json["refusal"], "IN_PROGRESS");
    assert_eq!(json["steps"][2]["machines"][0]["hubComputer"], true);
}

fn status(automatically: &str, automatic: bool) -> Value {
    let rollout = json!({
        "id": "r1", "version": "0.3.0", "startedAt": "2026-12-18T09:00:00+00:00",
        "automatic": automatic, "state": "RUNNING", "firstDeviceId": FIRST, "stoppedFor": null,
        "steps": [
            { "devices": [FIRST], "startedAt": "2026-12-18T09:00:00+00:00",
              "goodAt": "2026-12-18T09:05:00+00:00" },
            { "devices": ["d2"], "startedAt": null, "goodAt": null },
        ],
    });
    data(json!({ "updates": {
        "hubVersion": "0.3.0", "releases": [], "versionsInUse": [], "rollout": rollout,
        "setting": { "automatically": automatically, "window": null }, "releaseHost": null,
    } }))
}

#[tokio::test]
async fn od_w74_update_status_says_that_off_holds_an_open_automatic_rollout_only() {
    let hub = FakeHub::start().await;
    hub.answer("UpdateStatus", status("OFF", true))
        .answer("UpdateStatus", status("OFF", false))
        .answer("UpdateStatus", status("MACHINES", true));
    let held = "held: no new step starts while Update automatically is off";
    let run = hub.operator(TOKEN).run("update status").await;
    run.succeeds().prints(&["Next step", held]);
    for case in ["a rollout that a person started", "the setting on"] {
        let run = hub.operator(TOKEN).run("update status").await;
        run.succeeds();
        assert!(!run.stdout.contains(held), "{case}: {}", run.stdout);
    }
}
