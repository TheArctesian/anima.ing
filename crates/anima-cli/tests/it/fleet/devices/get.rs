//! `anima device get` (CMD-020, CMD-021).

use serde_json::{Value, json};

use super::{TOKEN, detail, fixture_devices, page};
use crate::kit::fake_hub::{FakeHub, data, refusal};

#[tokio::test]
async fn device_get_finds_a_device_by_its_exact_name() {
    let hub = FakeHub::start().await;
    let devices = fixture_devices();
    let mut longer = devices[0].clone();
    longer["name"] = json!(format!(
        "{}-backup",
        devices[0]["name"].as_str().expect("name")
    ));
    longer["id"] = json!("0190a000-0000-7000-8002-0000000000ff");
    hub.answer("DeviceList", page(&[devices[0].clone(), longer], None, 2))
        .answer("DeviceGet", detail(&devices[0]));
    let name = devices[0]["name"].as_str().expect("name");
    let run = hub.operator(TOKEN).run(&format!("device get {name}")).await;
    run.succeeds();
    let name_line = run.stdout.lines().find(|line| line.starts_with("Name"));
    assert!(
        name_line.is_some_and(|line| line.ends_with(name)),
        "{}",
        run.stdout
    );
    run.prints(&["SHA256:abc"]);
    let get = hub
        .seen()
        .into_iter()
        .find(|seen| seen.operation == "DeviceGet")
        .expect("a get");
    assert_eq!(get.variables["id"], devices[0]["id"]);

    let run = hub
        .operator(TOKEN)
        .run(&format!("device get {name} --json"))
        .await;
    let json = run.json();
    assert_eq!(
        (json["id"].clone(), json["ssh"]["credentialStored"].clone()),
        (devices[0]["id"].clone(), json!(true))
    );
    assert_eq!(json["metricsStale"], true);
    assert_eq!(json["readings"]["at"], "2026-11-13T09:00:00Z");
}

#[tokio::test]
async fn device_get_with_an_ambiguous_name_lists_the_matches() {
    let hub = FakeHub::start().await;
    let devices = fixture_devices();
    let mut twin = devices[0].clone();
    twin["id"] = json!("0190a000-0000-7000-8002-0000000000fe");
    hub.answer(
        "DeviceList",
        page(&[devices[0].clone(), twin.clone()], None, 2),
    );
    let name = devices[0]["name"].as_str().expect("name");
    let run = hub.operator(TOKEN).run(&format!("device get {name}")).await;
    run.exits(2);
    assert!(
        run.stderr.contains(devices[0]["id"].as_str().expect("id")),
        "{}",
        run.stderr
    );
    assert!(
        run.stderr.contains(twin["id"].as_str().expect("id")),
        "{}",
        run.stderr
    );
    assert!(hub.seen().iter().all(|seen| seen.operation != "DeviceGet"));
}

#[tokio::test]
async fn cmd_021_a_device_that_is_not_there_is_exit_3() {
    let hub = FakeHub::start().await;
    hub.answer("DeviceGet", data(json!({ "device": null })))
        .answer("DeviceList", page(&[], None, 0));
    let id = "0190a000-0000-7000-8002-00000000dead";
    let run = hub.operator(TOKEN).run(&format!("device get {id}")).await;
    run.exits(3);
    assert!(run.stderr.contains(id));

    let run = hub
        .operator(TOKEN)
        .run("device get no-such-name --json")
        .await;
    run.exits(3);
    assert_eq!(run.error()["code"], "NOT_FOUND");

    let refusing = FakeHub::start().await;
    refusing.answer("DeviceGet", refusal("NOT_FOUND", "No such device."));
    let run = refusing
        .operator(TOKEN)
        .run(&format!("device get {id}"))
        .await;
    assert_eq!(
        (run.code, run.stderr.contains("No such device.")),
        (3, true),
        "{run:?}"
    );
}

#[tokio::test]
async fn use_004_device_get_says_where_takes_work_is_off() {
    let hub = FakeHub::start().await;
    let devices = fixture_devices();
    let mut answer = detail(&devices[0]);
    answer["data"]["device"]["work"] = json!({ "onAtMachine": true, "onInHub": false,
        "heldOffUntil": null, "excluded": true });
    hub.answer("DeviceGet", answer);
    let id = devices[0]["id"].as_str().expect("id");
    let run = hub.operator(TOKEN).run(&format!("device get {id}")).await;
    run.succeeds();
    let line = run
        .stdout
        .lines()
        .find(|line| line.starts_with("Takes work"));
    assert!(
        line.is_some_and(|line| line.ends_with("off in the hub; only work that names it")),
        "{}",
        run.stdout
    );
}

#[tokio::test]
async fn ra_075_device_get_says_where_the_mac_address_came_from() {
    let hub = FakeHub::start().await;
    let devices = fixture_devices();
    let mut device = detail(&devices[0]);
    device["data"]["device"]["macAddress"] = json!("3c:22:fb:aa:bb:cc");
    device["data"]["device"]["macAddressSource"] = json!("REPORTED");
    hub.answer("DeviceList", page(&[devices[0].clone()], None, 1))
        .answer("DeviceGet", device);
    let name = devices[0]["name"].as_str().expect("name");
    let run = hub.operator(TOKEN).run(&format!("device get {name}")).await;
    run.succeeds();
    let line = run
        .stdout
        .lines()
        .find(|line| line.starts_with("Wake-on-LAN"));
    assert!(
        line.is_some_and(|line| line.ends_with("3c:22:fb:aa:bb:cc (reported)")),
        "{}",
        run.stdout
    );
}

/// The members of `Device` that a hub before R-897, OS5-A7, R-911 and "Keep awake" does not know.
const NEWER: [&str; 6] = [
    "daemonBuild",
    "expectedOfflineUntil",
    "osUpdate",
    "macAddressSource",
    "qualityPreset",
    "keepAwake",
];

/// The device of [`detail`] as such a hub gives it.
fn older_detail(node: &Value) -> Value {
    let mut answer = detail(node);
    let device = answer["data"]["device"].as_object_mut().expect("a device");
    for member in NEWER {
        device.remove(member);
    }
    answer
}

/// A validation error of a hub that does not know `field` of `Device` (R-790).
fn unknown(field: &str) -> Value {
    json!({ "message": format!("Unknown field \"{field}\" on type \"Device\"."),
        "locations": [{ "line": 21, "column": 5 }] })
}

#[tokio::test]
async fn r_790_device_get_on_an_older_hub_gives_the_device_without_the_newer_members() {
    let hub = FakeHub::start().await;
    let devices = fixture_devices();
    let id = devices[0]["id"].as_str().expect("id");
    let errors: Vec<Value> = NEWER.iter().map(|member| unknown(member)).collect();
    hub.answer("DeviceGet", json!({ "data": null, "errors": errors }))
        .answer("LegacyDeviceGet", older_detail(&devices[0]));
    let run = hub
        .operator(TOKEN)
        .run(&format!("device get {id} --json"))
        .await;
    run.succeeds();
    let json = run.json();
    assert_eq!(json["id"], devices[0]["id"]);
    for member in [
        "daemonBuild",
        "expectedOfflineUntil",
        "osUpdate",
        "macAddressSource",
    ] {
        assert_eq!(json[member], Value::Null, "{member}: {json}");
    }
    assert_eq!(
        json["qualityPreset"], "BALANCED",
        "the gateway's preset for such a hub"
    );
    assert_eq!(json["keepAwake"]["effective"], "NEVER");
    let seen = hub.seen();
    let operations: Vec<&str> = seen.iter().map(|seen| seen.operation.as_str()).collect();
    assert_eq!(operations, ["DeviceGet", "LegacyDeviceGet"]);
    assert_eq!(seen[0].variables, seen[1].variables);
    for member in NEWER {
        assert!(
            seen[0].query.contains(member) && !seen[1].query.contains(member),
            "{member}"
        );
    }
}

#[tokio::test]
async fn r_790_device_get_does_not_retry_an_error_of_a_different_member() {
    let hub = FakeHub::start().await;
    let devices = fixture_devices();
    let id = devices[0]["id"].as_str().expect("id");
    hub.answer(
        "DeviceGet",
        json!({ "data": null, "errors": [unknown("daemonBuild"), unknown("sessionLimit")] }),
    )
    .answer("LegacyDeviceGet", older_detail(&devices[0]));
    let run = hub.operator(TOKEN).run(&format!("device get {id}")).await;
    assert_ne!(run.code, 0, "{run:?}");
    assert!(run.stderr.contains("Unknown field"), "{}", run.stderr);
    assert!(
        hub.seen()
            .iter()
            .all(|seen| seen.operation != "LegacyDeviceGet")
    );
}
