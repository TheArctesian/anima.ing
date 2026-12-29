//! The link tools: `anima_link_devices` (FRN-009) and `anima_link_relay` (HMD-083).

use serde_json::json;

use super::structured;
use crate::kit::fake_hub::data;
use crate::mcp::session::{API_KEY, Desk, hub};

#[tokio::test]
async fn frn_009_link_devices_returns_the_devices_with_their_names_cleaned() {
    let hub = hub().await;
    let mut device = crate::fleet::link_device();
    device["name"] = json!("laptop\u{1b}[31m");
    hub.answer("LinkDevices", data(json!({ "linkDevices": [device] })));
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let answer = session.call("anima_link_devices", json!({})).await;
    let devices = &structured(&answer)["devices"];
    assert_eq!(devices[0]["fingerprint"], "1a2b3c4d");
    assert_eq!(devices[0]["path"], "RELAYED");
    // LNK-019: the bytes and the last handshake come through as the API gives them.
    assert_eq!(devices[0]["sentBytes"], 1_610_612_736.0);
    assert_eq!(devices[0]["lastHandshake"], "2030-05-06T07:08:09+00:00");
    let name = devices[0]["name"].as_str().unwrap();
    assert!(
        name.starts_with("laptop") && !name.contains('\u{1b}'),
        "{name}"
    );
    session.finish().await;
}

#[tokio::test]
async fn hmd_083_link_relay_gives_the_members_of_the_api_with_each_text_cleaned() {
    let hub = hub().await;
    let relay = |name: &str, kind: &str| json!({ "name": name, "nodes": [name], "kind": kind });
    let moving = json!({
        "relay": relay("ams\u{1b}[31m", "SHARED"), "next": relay("a.example.net", "OWN"),
        "moveStartedAt": "2030-05-06T07:08:09+00:00",
    });
    hub.answer("LinkRelay", data(json!({ "linkRelay": moving })));
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let answer = session.call("anima_link_relay", json!({})).await;
    let given = structured(&answer);
    for text in [&given["relay"]["name"], &given["relay"]["nodes"][0]] {
        let text = text.as_str().unwrap();
        assert!(
            text.starts_with("ams") && !text.contains('\u{1b}'),
            "{text}"
        );
    }
    assert_eq!(given["next"], moving["next"]);
    assert_eq!(given["relay"]["kind"], "SHARED");
    assert_eq!(given["moveStartedAt"], moving["moveStartedAt"]);
    session.finish().await;
}
