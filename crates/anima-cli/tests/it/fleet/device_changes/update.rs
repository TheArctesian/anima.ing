//! CMD-020.

use serde_json::json;

use super::{DEVICE, TOKEN, saved};
use crate::kit::fake_hub::{FakeHub, data};

#[tokio::test]
async fn cmd_020_device_update_sends_only_the_fields_that_have_a_flag() {
    let hub = FakeHub::start().await;
    hub.answer(
        "DeviceUpdate",
        data(json!({ "updateDevice": saved("nas") })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!(
            "device update {DEVICE} --maintenance true --clear-tags"
        ))
        .await;
    run.succeeds();
    let variables = hub.sent("DeviceUpdate");
    assert_eq!(variables["id"], DEVICE);
    assert_eq!(
        variables["input"],
        json!({ "maintenance": true, "tags": [] })
    );

    let run = hub
        .operator(TOKEN)
        .run(&format!("device update {DEVICE}"))
        .await;
    run.exits(2);
    run.says("Nothing to change");
}

#[tokio::test]
async fn ra_069_device_update_sets_the_quality_preset() {
    let hub = FakeHub::start().await;
    hub.answer(
        "DeviceUpdate",
        data(json!({ "updateDevice": saved("nas") })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("device update {DEVICE} --quality-preset low"))
        .await;
    run.succeeds();
    assert_eq!(
        hub.sent("DeviceUpdate")["input"],
        json!({ "qualityPreset": "LOW" })
    );
}

#[tokio::test]
async fn cmd_020_device_update_lays_a_group_flag_over_the_current_group() {
    let hub = FakeHub::start().await;
    hub.answer(
        "DeviceCurrent",
        current(&json!({ "enabled": true, "port": 22, "username": "root", "auth": "PRIVATE_KEY" })),
    )
    .answer(
        "DeviceUpdate",
        data(json!({ "updateDevice": saved("nas") })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!(
            "device update {DEVICE} --ssh-port 2222 --transfer-upload false"
        ))
        .await;
    run.succeeds();
    assert_eq!(
        hub.sent("DeviceUpdate")["input"],
        json!({
            "ssh": { "enabled": true, "port": 2222, "username": "root", "auth": "PRIVATE_KEY" },
            "transfer": { "upload": false, "download": false, "copy": true, "paste": true },
        }),
        "the user name, the auth and the other policy flags are the current ones"
    );
    let read = hub
        .seen()
        .into_iter()
        .find(|seen| seen.operation == "DeviceCurrent")
        .expect("the current values were read");
    assert!(
        !read.query.contains("credentialStored") && !read.query.contains("hostKey"),
        "the current values read hold no credential: {}",
        read.query
    );
}

fn current(ssh: &serde_json::Value) -> serde_json::Value {
    data(json!({ "device": {
        "ssh": ssh,
        "rdp": { "enabled": false, "port": 3389, "username": "admin", "domain": null,
            "security": "NLA", "ignoreCertificate": false, "resizeMethod": "DISPLAY_UPDATE",
            "audioOut": true, "microphone": false, "sharedDrive": false },
        "vnc": { "enabled": false, "port": 5900, "username": null },
        "transfer": { "upload": true, "download": false, "copy": true, "paste": true },
    }}))
}

#[tokio::test]
async fn first_ssh_login_enables_password_access_with_one_flag() {
    for explicit_off in [false, true] {
        let hub = FakeHub::start().await;
        hub.answer(
            "DeviceCurrent",
            current(&json!({"enabled": false, "port": 22, "username": "", "auth": "PRIVATE_KEY"})),
        )
        .answer("DeviceUpdate", data(json!({"updateDevice": saved("nas")})));
        let off = if explicit_off {
            "--ssh-enabled false"
        } else {
            ""
        };
        let line = format!("device update {DEVICE} --ssh-username operator {off}");
        hub.operator(TOKEN).run(&line).await.succeeds();
        assert_eq!(
            hub.sent("DeviceUpdate")["input"]["ssh"],
            json!({
                "enabled": !explicit_off, "port": 22, "username": "operator", "auth": "PASSWORD"
            })
        );
    }
}
