//! AOS-048: `anima device get` shows what an Anima OS device found wrong with itself.

use serde_json::{Value, json};

use super::{TOKEN, detail, fixture_devices};
use crate::kit::fake_hub::FakeHub;

async fn shown(report: Value) -> String {
    answered(json!({ "data": { "device": { "machineCheck": report } } })).await
}

/// What the command prints for an Anima OS device when the hub answers its checks with `answer`.
async fn answered(answer: Value) -> String {
    let hub = FakeHub::start().await;
    let mut device = detail(&fixture_devices()[0]);
    device["data"]["device"]["daemonBuild"] = json!({ "versionKnown": false, "commit": null,
        "architecture": "x86_64", "updater": "ANIMA_OS" });
    device["data"]["device"]["keepAwake"] =
        json!({ "chosen": "ALWAYS", "effective": "ALWAYS", "state": "HELD" });
    let id = device["data"]["device"]["id"].as_str().expect("an id");
    let command = format!("device get {id}");
    hub.answer("DeviceGet", device)
        .answer("DeviceMachineCheck", answer);
    let run = hub.operator(TOKEN).run(&command).await;
    run.succeeds();
    run.stdout.clone()
}

fn check(id: &str, title: &str, state: &str) -> Value {
    json!({ "id": id, "title": title, "state": state,
        "help": format!("https://www.anima.ing/support#{}", id.replace('.', "-")) })
}

fn row<'a>(text: &'a str, title: &str) -> Option<&'a str> {
    text.lines().find(|line| line.starts_with(title))
}

#[tokio::test]
async fn aos_048_device_get_lists_each_check_that_is_not_ok() {
    let text = shown(
        json!({ "checkedAt": "2026-12-29T09:00:00+00:00", "outOfDate": false,
        "checks": [check("os.docker", "Docker", "PROBLEM"), check("os.disk", "Disk", "OK"),
            check("os.clock", "Clock", "COULD_NOT_CHECK"),
            check("os.watchdog", "Watchdog", "A_LATER_STATE")] }),
    )
    .await;
    assert!(row(&text, "Machine check").is_some_and(|line| line.contains("1 of 4 OK")));
    assert!(row(&text, "Docker").is_some_and(|line| {
        line.contains("problem") && line.contains("https://www.anima.ing/support#os-docker")
    }));
    assert!(row(&text, "Clock").is_some_and(|line| line.contains("could not check")));
    assert!(row(&text, "Watchdog").is_some_and(|line| line.contains("unknown")));
    assert_eq!(row(&text, "Disk"), None, "{text}");
}

#[tokio::test]
async fn aos_048_old_checks_are_out_of_date_and_never_ok() {
    let text = shown(
        json!({ "checkedAt": "2026-12-29T09:00:00+00:00", "outOfDate": true,
        "checks": [check("os.disk", "Disk", "OUT_OF_DATE")] }),
    )
    .await;
    let line = row(&text, "Machine check").expect("a row");
    assert!(
        line.contains("out of date") && !line.contains("OK"),
        "{line}"
    );
}

/// Only the checks are missing: each other newer member keeps the value that the hub gave.
#[tokio::test]
async fn r_790_a_hub_that_does_not_know_the_checks_still_gives_the_whole_device() {
    let text = answered(json!({ "data": null, "errors": [{
        "message": "Unknown field \"machineCheck\" on type \"Device\".",
        "locations": [{ "line": 3, "column": 5 }] }] }))
    .await;
    assert_eq!(row(&text, "Machine check"), None, "{text}");
    assert!(text.contains("always"), "{text}");
}
