//! LVS-010, MCP-004, MCP-017: the screen-sharing tools start and read a setup, and no tool takes
//! or returns the password.

use serde_json::{Value, json};

use super::reads::DEVICE;
use super::session::{API_KEY, Desk, LOGIN_TOKEN, assert_protocol_only, hub};
use crate::kit::fake_hub::{FakeHub, data};

fn structured(answer: &Value) -> &Value {
    assert_eq!(answer["isError"], false, "{answer}");
    &answer["structuredContent"]
}

fn no_password_selected(hub: &FakeHub) {
    assert!(
        hub.seen()
            .iter()
            .flat_map(|seen| seen.query.lines().map(str::to_owned).collect::<Vec<_>>())
            .filter(|line| !line.trim_start().starts_with('#'))
            .all(|line| !line.to_lowercase().contains("password")),
        "a document selects a password"
    );
}

#[tokio::test]
async fn lvs_010_screen_sharing_set_up_starts_the_setup_and_takes_only_the_device() {
    let hub = hub().await;
    hub.answer(
        "ScreenSharingSetUp",
        data(json!({ "setUpScreenSharing": { "state": "PENDING",
            "requestedAt": "2026-11-28T09:00:00Z", "finishedAt": null, "message": null } })),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &["--allow-write"]).await;
    let listed = session.request("tools/list", json!({})).await;
    let tool = listed["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .find(|tool| tool["name"] == "anima_screen_sharing_set_up")
        .expect("listed for a login token")
        .clone();
    let inputs: Vec<&String> = tool["inputSchema"]["properties"]
        .as_object()
        .expect("properties")
        .keys()
        .collect();
    assert_eq!(inputs, ["device"]);
    let answer = session
        .call("anima_screen_sharing_set_up", json!({ "device": DEVICE }))
        .await;
    assert_eq!(structured(&answer)["setup"]["state"], "PENDING");
    let sent = hub.seen().pop().expect("a request");
    assert_eq!(sent.operation, "ScreenSharingSetUp");
    assert_eq!(sent.variables["deviceId"], DEVICE);
    no_password_selected(&hub);
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, LOGIN_TOKEN);
}

#[tokio::test]
async fn lvs_010_screen_sharing_get_reads_the_setup_with_an_api_key() {
    let hub = hub().await;
    hub.answer(
        "ScreenSharingStatus",
        data(json!({ "device": { "id": DEVICE, "name": "pop-os",
            "screenSharingSetup": { "state": "SET", "requestedAt": "2026-11-28T09:00:00Z",
                "finishedAt": "2026-11-28T09:00:05Z", "message": null },
            "vnc": { "enabled": true, "port": 5900, "username": null,
                "credentialStored": true, "credentialSource": "DAEMON" } } })),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let names = session.tool_names().await;
    assert!(names.iter().any(|name| name == "anima_screen_sharing_get"));
    assert!(
        names
            .iter()
            .all(|name| name != "anima_screen_sharing_set_up"),
        "the set-up tool needs a login token"
    );
    let answer = session
        .call("anima_screen_sharing_get", json!({ "device": DEVICE }))
        .await;
    let device = &structured(&answer)["device"];
    assert_eq!(device["screenSharingSetup"]["state"], "SET");
    assert_eq!(device["vnc"]["credentialSource"], "DAEMON");
    no_password_selected(&hub);
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}
