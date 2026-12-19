//! R-905, AOS-034, MCP-006: the reports of Anima OS are read-only tools that a read key may call,
//! and no tool turns the automatic switch.

use serde_json::json;

use super::{DEVICE, structured};
use crate::kit::fake_hub::data;
use crate::mcp::session::{API_KEY, Desk, LOGIN_TOKEN, assert_protocol_only, hub};

#[tokio::test]
async fn aos_034_a_read_key_lists_the_os_devices_and_the_history_of_one() {
    let hub = hub().await;
    hub.answer(
        "OsUpdateFleet",
        data(
            json!({ "osUpdateFleet": { "releases": 1, "oldestRelease": null, "devices": [
            { "id": DEVICE, "name": "nas", "expectedOfflineUntil": null,
              "osUpdate": { "release": "20261217033000", "staged": null, "channel": null,
                "checkedAt": null, "boot": "UNKNOWN", "hubConfirmed": null, "last": null,
                "unattended": null, "restart": null,
                "receivedAt": "2026-12-18T03:00:00+00:00" } },
        ] } }),
        ),
    )
    .answer(
        "DeviceOsUpdateHistory",
        data(json!({ "device": { "name": "nas", "osUpdateHistory": [
            { "at": "2026-12-17T03:10:00+00:00", "version": "20261217033000",
              "result": "HELD", "previous": null, "recordedAt": "2026-12-17T03:11:00+00:00" },
        ] } })),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let listed = session.call("anima_device_os_update_list", json!({})).await;
    let fleet = structured(&listed);
    assert_eq!(fleet["releases"], 1);
    assert_eq!(fleet["devices"][0]["osUpdate"]["boot"], "UNKNOWN");
    let read = session
        .call(
            "anima_device_os_update_history",
            json!({ "device": DEVICE }),
        )
        .await;
    let history = structured(&read);
    assert_eq!(history["history"][0]["result"], "HELD");
    assert_eq!(hub.sent("DeviceOsUpdateHistory")["first"], 20);
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}

/// MCP-006, cli-mcp-plan Section 7: the automatic switch is a trust decision; no tool takes it.
#[tokio::test]
async fn r_905_no_tool_turns_the_automatic_switch() {
    let hub = hub().await;
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let listed = session.request("tools/list", json!({})).await;
    for tool in listed["tools"].as_array().expect("tools") {
        let text = tool.to_string();
        assert!(
            !text.contains("AUTOMATIC_ON") && !text.contains("automatic_on"),
            "{}",
            tool["name"]
        );
    }
    let refused = session
        .call(
            "anima_device_os_update",
            json!({ "device": DEVICE, "action": "automatic_on" }),
        )
        .await;
    assert_eq!(refused["isError"], true, "{refused}");
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, LOGIN_TOKEN);
}
