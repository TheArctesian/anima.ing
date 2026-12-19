//! `anima device os-update list`, `history` and `automatic` (R-905, AOS-034, AOS-046, CMD-030).

use serde_json::{Value, json};

use super::{TOKEN, detail, fixture_devices};
use crate::kit::fake_hub::{FakeHub, data};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";

fn report(release: &str, checked: &Value) -> Value {
    json!({ "release": release, "staged": null, "channel": null, "checkedAt": checked,
        "boot": "CURRENT", "hubConfirmed": null, "last": null,
        "unattended": { "enabled": true, "window": null, "waitingOn": null },
        "restart": null, "receivedAt": "2026-12-18T03:00:00+00:00" })
}

#[tokio::test]
async fn aos_034_the_list_marks_the_oldest_release_and_a_device_never_checked() {
    let hub = FakeHub::start().await;
    hub.answer(
        "OsUpdateFleet",
        data(
            json!({ "osUpdateFleet": { "releases": 2, "oldestRelease": "20261216033000",
            "devices": [
                { "id": DEVICE, "name": "nas", "expectedOfflineUntil": null,
                  "osUpdate": report("20261216033000", &Value::Null) },
                { "id": "0190a000-0000-7000-8002-000000000002", "name": "pi",
                  "expectedOfflineUntil": "2026-12-18T03:15:00+00:00",
                  "osUpdate": report("20261217033000", &json!("2026-12-18T02:00:00+00:00")) },
            ] } }),
        ),
    );
    let run = hub.operator(TOKEN).run("device os-update list").await;
    run.succeeds().prints(&[
        "NAME",
        "20261216033000 (oldest)",
        "not checked yet",
        "Expected offline until 2026-12-18T03:15:00+00:00",
    ]);
    assert!(
        run.stderr
            .contains("The fleet runs 2 releases; the oldest is 20261216033000.")
    );
    assert_eq!(
        hub.operations(),
        ["OsUpdateFleet"],
        "no device is resolved for the list"
    );
}

#[tokio::test]
async fn aos_034_the_history_lists_the_entries_of_one_device() {
    let hub = FakeHub::start().await;
    hub.answer(
        "DeviceOsUpdateHistory",
        data(json!({ "device": { "name": "nas", "osUpdateHistory": [
            { "at": "2026-12-17T03:10:00+00:00", "version": "20261217033000",
              "result": "ROLLED_BACK", "previous": "20261216033000",
              "recordedAt": "2026-12-17T03:11:00+00:00" },
        ] } })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("device os-update {DEVICE} history"))
        .await;
    run.succeeds()
        .prints(&["RESULT", "rolled back", "20261216033000"]);
    assert_eq!(hub.sent("DeviceOsUpdateHistory")["first"], 20);
}

#[tokio::test]
async fn r_905_the_automatic_switch_sends_its_fixed_action_and_no_review() {
    let hub = FakeHub::start().await;
    hub.answer(
        "RequestDeviceOsUpdate",
        data(json!({ "requestDeviceOsUpdate": true })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("device os-update {DEVICE} automatic off"))
        .await;
    run.succeeds();
    let sent = hub.sent("RequestDeviceOsUpdate");
    assert_eq!(
        (
            sent["action"].clone(),
            sent["confirmed"].clone(),
            sent["reviewRevision"].clone()
        ),
        (json!("AUTOMATIC_OFF"), json!(false), Value::Null)
    );

    for command in [
        format!("device os-update {DEVICE} automatic"),
        format!("device os-update {DEVICE} status on"),
        format!("device os-update {DEVICE} automatic on --confirm-restart"),
    ] {
        let refused = hub.operator(TOKEN).run(&command).await;
        assert_eq!(refused.code, 2, "{command}: {refused:?}");
    }
    assert_eq!(hub.operations().len(), 1, "a refused switch reaches no hub");
}

#[tokio::test]
async fn aos_046_device_get_shows_expected_offline_and_the_release() {
    let hub = FakeHub::start().await;
    let mut device = fixture_devices()[0].clone();
    device["expectedOfflineUntil"] = json!("2026-12-18T03:15:00+00:00");
    device["osUpdate"] = json!({ "release": "20261217033000", "staged": "20261218033000",
        "boot": "FALLBACK", "unattended": { "enabled": false } });
    let mut ready = device.clone();
    ready["expectedOfflineUntil"] = Value::Null;
    hub.answer("DeviceGet", detail(&device))
        .answer("DeviceGet", detail(&ready));
    let id = device["id"].as_str().expect("an id").to_owned();
    let run = hub.operator(TOKEN).run(&format!("device get {id}")).await;
    run.succeeds().prints(&[
        "Expected offline until 2026-12-18T03:15:00+00:00",
        "20261217033000",
        "20261218033000",
    ]);
    let boot = run.stdout.lines().find(|line| line.starts_with("Boot"));
    assert!(
        boot.is_some_and(|line| line.contains("Expected offline")),
        "{}",
        run.stdout
    );

    let run = hub.operator(TOKEN).run(&format!("device get {id}")).await;
    let boot = run.stdout.lines().find(|line| line.starts_with("Boot"));
    assert!(
        boot.is_some_and(|line| line.ends_with("fallback")),
        "{}",
        run.stdout
    );
}
