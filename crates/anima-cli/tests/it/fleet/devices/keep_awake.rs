//! `anima device keep-awake` and its row in `anima device get`.

use serde_json::{Value, json};

use super::{TOKEN, detail, fixture_devices};
use crate::kit::fake_hub::{FakeHub, data};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";

#[tokio::test]
async fn keep_awake_sets_each_mode_and_the_default_as_null() {
    for (word, mode) in [
        ("never", json!("NEVER")),
        ("on-mains", json!("ON_MAINS")),
        ("always", json!("ALWAYS")),
        ("default", Value::Null),
    ] {
        let hub = FakeHub::start().await;
        let setting = json!({ "chosen": mode, "effective": "ON_MAINS", "state": "HELD" });
        hub.answer(
            "KeepAwakeSet",
            data(json!({ "setDeviceKeepAwake": setting })),
        );
        let run = hub
            .operator(TOKEN)
            .run(&format!("device keep-awake {DEVICE} {word} --json"))
            .await;
        run.succeeds();
        assert_eq!(run.json(), setting);
        let sent = hub.seen().pop().expect("a request");
        assert_eq!(sent.variables, json!({ "deviceId": DEVICE, "mode": mode }));
    }
}

#[tokio::test]
async fn keep_awake_says_when_the_daemon_does_not_take_the_setting() {
    let hub = FakeHub::start().await;
    let setting = json!({ "chosen": "ALWAYS", "effective": "ALWAYS", "state": null });
    hub.answer(
        "KeepAwakeSet",
        data(json!({ "setDeviceKeepAwake": setting })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("device keep-awake {DEVICE} always"))
        .await;
    run.succeeds();
    run.prints(&["always; the daemon does not report it"]);
    assert!(run.stderr.contains("Install or update"), "{}", run.stderr);
}

#[tokio::test]
async fn device_get_shows_the_mode_and_what_the_daemon_does() {
    let hub = FakeHub::start().await;
    let mut device = detail(&fixture_devices()[0]);
    device["data"]["device"]["keepAwake"] =
        json!({ "chosen": null, "effective": "ON_MAINS", "state": "ON_BATTERY" });
    hub.answer("DeviceGet", device);
    let run = hub
        .operator(TOKEN)
        .run(&format!("device get {DEVICE}"))
        .await;
    run.succeeds();
    run.prints(&["on mains power (default); can sleep, it runs on its battery"]);
}
