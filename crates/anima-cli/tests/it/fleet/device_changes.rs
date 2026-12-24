//! CMD-020, CMD-024, CMD-021.

mod update;

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data, refusal};

const TOKEN: &str = "login-token-for-device-change-tests";
const SITE: &str = "0190a000-0000-7000-8001-000000000001";
const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";

fn saved(name: &str) -> Value {
    json!({
        "id": DEVICE, "name": name, "host": "10.0.0.9", "kind": "server", "os": "LINUX",
        "tags": ["infra", "lab"], "status": "UNKNOWN", "site": { "id": SITE, "name": "home" },
    })
}

#[tokio::test]
async fn cmd_020_device_create_sends_the_flags_as_the_k1_input_and_prints_the_device() {
    let hub = FakeHub::start().await;
    hub.answer(
        "DeviceCreate",
        data(json!({ "createDevice": saved("nas") })),
    );
    let run = hub.operator(TOKEN).run(&format!("device create nas --site {SITE} --host 10.0.0.9 --tag infra --tag lab --os linux --ssh-username operator --ssh-port 2222 --transfer-upload false --no-default-check")).await;
    run.succeeds();
    assert_eq!(
        hub.sent("DeviceCreate")["input"],
        json!({
            "siteId": SITE, "name": "nas", "host": "10.0.0.9", "tags": ["infra", "lab"],
            "os": "LINUX", "addDefaultCheck": false,
            "ssh": { "enabled": true, "port": 2222, "username": "operator", "auth": "PASSWORD" },
            "transfer": { "upload": false },
        })
    );
    let name_line = run.stdout.lines().find(|line| line.starts_with("Name"));
    assert!(
        name_line.is_some_and(|line| line.ends_with("nas")),
        "{}",
        run.stdout
    );
    assert!(run.stdout.contains(DEVICE), "{}", run.stdout);
}

#[tokio::test]
async fn cmd_020_device_create_json_keeps_the_k1_field_names() {
    let hub = FakeHub::start().await;
    hub.answer(
        "DeviceCreate",
        data(json!({ "createDevice": saved("nas") })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("device create nas --site {SITE} --host h --json"))
        .await;
    run.succeeds();
    assert_eq!(run.json()["id"], DEVICE);
    assert_eq!(run.json()["site"]["name"], "home");
}

#[tokio::test]
async fn cmd_020_a_settings_group_without_its_user_name_is_refused_before_any_request() {
    let hub = FakeHub::start().await;
    let run = hub
        .operator(TOKEN)
        .run(&format!(
            "device create nas --site {SITE} --host h --rdp-port 3390"
        ))
        .await;
    run.exits(2);
    run.says("--rdp-username");
    assert_eq!(hub.operations(), Vec::<String>::new());
}

#[tokio::test]
async fn cmd_021_a_forbidden_create_is_exit_5() {
    let hub = FakeHub::start().await;
    hub.answer(
        "DeviceCreate",
        refusal("FORBIDDEN", "A read key cannot change devices."),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("device create nas --site {SITE} --host h"))
        .await;
    run.exits(5);
    run.says("A read key cannot change devices.");
}

#[tokio::test]
async fn cmd_024_device_delete_needs_yes_and_then_prints_the_deleted_id() {
    let hub = FakeHub::start().await;
    hub.answer("DeviceDelete", data(json!({ "deleteDevice": DEVICE })));
    let run = hub
        .operator(TOKEN)
        .run(&format!("device delete {DEVICE}"))
        .await;
    run.exits(2);
    run.says("--yes");
    assert!(
        hub.operations().is_empty(),
        "nothing is sent before the confirmation"
    );

    let run = hub
        .operator(TOKEN)
        .run(&format!("device delete {DEVICE} --yes"))
        .await;
    run.succeeds();
    assert!(run.stdout.contains(DEVICE), "{}", run.stdout);
    assert_eq!(hub.sent("DeviceDelete")["id"], DEVICE);
}

#[tokio::test]
async fn cmd_020_device_wake_prints_the_sender_and_its_way_and_a_refusal_keeps_its_code() {
    let hub = FakeHub::start().await;
    hub.answer(
        "DeviceWake",
        data(json!({ "wakeDevice": {
            "sentAt": "2026-11-13T09:00:00+00:00", "relayName": "nas-home", "route": "LINK_DEVICE"
        } })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("device wake {DEVICE}"))
        .await;
    run.succeeds();
    run.prints(&["nas-home", "a device of the link on the same network"]);
    assert_eq!(hub.sent("DeviceWake")["deviceId"], DEVICE);

    let refusing = FakeHub::start().await;
    refusing.answer(
        "DeviceWake",
        refusal("VALIDATION", "The site has no wake relay."),
    );
    let run = refusing
        .operator(TOKEN)
        .run(&format!("device wake {DEVICE}"))
        .await;
    run.exits(2);
    run.says("no wake relay");
}

#[tokio::test]
async fn cmd_020_device_test_shows_the_host_key_and_the_command_that_trusts_it() {
    let hub = FakeHub::start().await;
    hub.answer(
        "DeviceTest",
        data(json!({ "testConnection": {
            "reachable": true, "authenticated": false,
            "hostKey": { "algorithm": "ssh-ed25519", "fingerprintSha256": "SHA256:newkey",
                         "firstSeenAt": "2026-11-13T09:00:00+00:00" },
            "hostKeyChanged": false, "message": "The host key is not accepted yet.",
            "serverCertificate": null, "certificateChanged": false, "certificateMatched": false,
        }})),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("device test {DEVICE} --protocol ssh"))
        .await;
    run.succeeds();
    run.prints(&["ssh-ed25519 SHA256:newkey"]);
    assert!(
        run.stderr.contains(&format!(
            "anima device trust accept-host-key {DEVICE} SHA256:newkey"
        )),
        "{}",
        run.stderr
    );
    assert_eq!(
        hub.sent("DeviceTest")["input"],
        json!({ "deviceId": DEVICE, "protocol": "SSH" })
    );
}

#[tokio::test]
async fn cmd_020_device_metrics_and_uptime_read_a_range_and_a_window() {
    let hub = FakeHub::start().await;
    let point = |value: f64| json!({ "at": "2026-11-13T09:00:00+00:00", "value": value, "min": null, "max": null });
    hub.answer(
        "DeviceMetrics",
        data(json!({ "device": { "id": DEVICE, "name": "nas", "storage":{"report":null}, "metrics": [
            { "kind": "CPU_PERCENT", "label": "", "gpuIndex": null, "points": [point(10.0), point(30.0)] },
        ]}})),
    )
    .answer(
        "DeviceUptime",
        data(json!({ "device": { "id": DEVICE, "name": "nas", "uptime": 0.9991 } })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("device metrics {DEVICE} --range day"))
        .await;
    run.succeeds();
    let row = run
        .stdout
        .lines()
        .find(|line| line.starts_with("CPU_PERCENT"))
        .expect("a row");
    assert!(row.contains("30.00") && row.contains("10.00"), "{row}");
    assert_eq!(hub.sent("DeviceMetrics")["range"], "DAY");

    let run = hub
        .operator(TOKEN)
        .run(&format!("device uptime {DEVICE} --window week"))
        .await;
    run.succeeds();
    run.prints(&["99.91 %"]);
    assert_eq!(hub.sent("DeviceUptime")["window"], "WEEK");
}

#[tokio::test]
async fn cmd_020_c7_a_delete_prints_the_bare_id_with_json() {
    let hub = FakeHub::start().await;
    hub.answer("DeviceDelete", data(json!({ "deleteDevice": DEVICE })));
    let run = hub
        .operator(TOKEN)
        .run(&format!("device delete {DEVICE} --yes --json"))
        .await;
    run.succeeds();
    assert_eq!(
        run.json(),
        json!(DEVICE),
        "the root field's value, not an envelope"
    );
}
