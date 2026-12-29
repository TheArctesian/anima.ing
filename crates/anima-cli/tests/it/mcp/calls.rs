//! MCP tool calls (MCP-007, MCP-009, MCP-010, R-122).

use serde_json::{Value, json};

use super::session::{Desk, LOGIN_TOKEN, assert_protocol_only, hub};
use crate::fleet::devices::{detail, fixture_devices, page};
use crate::kit::fake_hub::{data, refusal};

const MISSING: &str = "0190a000-0000-7000-8001-0000000000ff";

#[tokio::test]
async fn mcp_009_devices_search_returns_names_and_ids_as_structured_content() {
    let hub = hub().await;
    let devices = fixture_devices();
    hub.answer(
        "DeviceList",
        page(&devices[..2], Some("c-next"), devices.len()),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let answer = session
        .call("anima_devices_search", json!({ "name": "a", "limit": 2 }))
        .await;
    assert_eq!(answer["isError"], false, "{answer}");
    let found = &answer["structuredContent"];
    assert_eq!(found["devices"][0]["name"], devices[0]["name"]);
    assert_eq!(found["devices"][0]["id"], devices[0]["id"]);
    assert_eq!(found["devices"][0]["metricsSource"], "DAEMON");
    assert_eq!(found["devices"][0]["metricsStale"], true);
    assert_eq!(
        found["devices"][0]["readings"]["at"],
        "2026-11-13T09:00:00Z"
    );
    assert_eq!(found["devices"][1].get("readings"), Some(&json!(null)));
    assert!(
        found["devices"][0].get("host").is_none(),
        "short by default"
    );
    assert_eq!(found["nextCursor"], "c-next");
    assert_eq!(found["totalCount"], devices.len());
    let sent = hub.seen().pop().expect("a search");
    assert_eq!(sent.variables["first"], 2);
    assert_eq!(
        sent.authorization.as_deref(),
        Some("Bearer login-token-for-mcp-tests")
    );
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, LOGIN_TOKEN);
}

#[tokio::test]
async fn r_122_device_get_in_detail_gives_the_daemon_version() {
    let hub = hub().await;
    let devices = fixture_devices();
    let id = devices[0]["id"].as_str().expect("an id").to_owned();
    let mut device = detail(&devices[0]);
    device["data"]["device"]["metricsSource"] = json!("AGENT");
    device["data"]["device"]["daemonVersion"] = json!("0.3.1");
    let web = data(json!({ "device": { "id": id, "name": devices[0]["name"],
        "webInterfaces": [], "webInterfaceSuggestions": [] } }));
    hub.answer("DeviceGet", device.clone())
        .answer("WebList", web.clone())
        .answer("DeviceGet", device)
        .answer("WebList", web);
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let answer = session
        .call("anima_device_get", json!({ "device": id, "detail": true }))
        .await;
    assert_eq!(answer["isError"], false, "{answer}");
    assert_eq!(
        answer["structuredContent"]["device"]["daemonVersion"],
        "0.3.1"
    );
    let short = session
        .call("anima_device_get", json!({ "device": id }))
        .await;
    assert_eq!(short["structuredContent"]["device"]["metricsStale"], true);
    assert_eq!(
        short["structuredContent"]["device"]["readings"]["at"],
        "2026-11-13T09:00:00Z"
    );
    assert!(
        short["structuredContent"]["device"]
            .get("daemonVersion")
            .is_none(),
        "short by default: {short}"
    );
    session.finish().await;
}

#[tokio::test]
async fn r_790_device_get_on_an_older_hub_gives_the_device_without_the_newer_members() {
    let hub = hub().await;
    let devices = fixture_devices();
    let id = devices[0]["id"].as_str().expect("an id").to_owned();
    let unknown = json!({ "message": "Unknown field \"osUpdate\" on type \"Device\".",
        "locations": [{ "line": 29, "column": 5 }] });
    let web = data(json!({ "device": { "id": id, "name": devices[0]["name"],
        "webInterfaces": [], "webInterfaceSuggestions": [] } }));
    hub.answer("DeviceGet", json!({ "data": null, "errors": [unknown] }))
        .answer("LegacyDeviceGet", {
            let mut older = detail(&devices[0]);
            for member in ["osUpdate", "macAddressSource", "qualityPreset", "keepAwake"] {
                older["data"]["device"]
                    .as_object_mut()
                    .expect("a device")
                    .remove(member);
            }
            older
        })
        .answer("WebList", web);
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let answer = session
        .call("anima_device_get", json!({ "device": id }))
        .await;
    assert_eq!(answer["isError"], false, "{answer}");
    assert_eq!(answer["structuredContent"]["device"]["id"], json!(id));
    assert_eq!(
        answer["structuredContent"]["device"].get("osUpdate"),
        Some(&Value::Null),
        "{answer}"
    );
}

#[tokio::test]
async fn r_897_aos_048_device_get_gives_the_updater_and_the_checks_of_an_anima_os_device() {
    let hub = hub().await;
    let devices = fixture_devices();
    let id = devices[0]["id"].as_str().expect("an id").to_owned();
    let mut device = detail(&devices[0]);
    device["data"]["device"]["metricsSource"] = json!("DAEMON");
    device["data"]["device"]["daemonBuild"] = json!({ "versionKnown": false, "commit": null,
        "architecture": "x86_64", "updater": "ANIMA_OS" });
    let web = data(json!({ "device": { "id": id, "name": devices[0]["name"],
        "webInterfaces": [], "webInterfaceSuggestions": [] } }));
    let report = json!({ "checkedAt": "2026-12-29T09:00:00+00:00", "outOfDate": true,
        "checks": [{ "id": "os.disk", "title": "Disk", "state": "OUT_OF_DATE",
            "help": "https://www.anima.ing/support#os-disk" }] });
    let checks = data(json!({ "device": { "machineCheck": report } }));
    hub.answer("DeviceGet", device)
        .answer("DeviceMachineCheck", checks)
        .answer("WebList", web);
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let short = session
        .call("anima_device_get", json!({ "device": id }))
        .await;
    assert_eq!(short["isError"], false, "{short}");
    let build = &short["structuredContent"]["device"]["daemonBuild"];
    assert_eq!(build["updater"], "ANIMA_OS", "in the short answer: {short}");
    assert_eq!(build["versionKnown"], false);
    assert_eq!(short["structuredContent"]["device"]["machineCheck"], report);
    session.finish().await;
}

#[tokio::test]
async fn mcp_010_a_hub_not_found_is_a_tool_error_that_says_what_to_call_next() {
    let hub = hub().await;
    hub.answer("DeviceGet", refusal("NOT_FOUND", "No such device."));
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let answer = session
        .call("anima_device_get", json!({ "device": MISSING }))
        .await;
    assert_eq!(answer["isError"], true, "{answer}");
    let text = answer["content"][0]["text"].as_str().unwrap_or_default();
    assert!(text.contains("anima_devices_search"), "{text}");
    session.finish().await;
}

#[tokio::test]
async fn mcp_010_wrong_arguments_are_a_tool_error_and_reach_no_hub() {
    let hub = hub().await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let answer = session
        .call(
            "anima_device_get",
            json!({ "device": "a", "password": "x" }),
        )
        .await;
    assert_eq!(answer["isError"], true, "{answer}");
    session.finish().await;
    assert_eq!(hub.seen().len(), 1, "only the token check");
}

#[tokio::test]
async fn mcp_007_a_delete_without_the_exact_name_never_reaches_the_hub() {
    let hub = hub().await;
    let devices = fixture_devices();
    let name = devices[0]["name"].as_str().expect("a name").to_owned();
    let id = devices[0]["id"].as_str().expect("an id").to_owned();
    hub.answer(
        "DeviceUptime",
        data(json!({ "device": { "id": id, "name": name, "uptime": null } })),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &["--allow-write"]).await;
    let by_name = session
        .call(
            "anima_device_delete",
            json!({ "device": name, "confirm": "yes" }),
        )
        .await;
    assert_eq!(by_name["isError"], true, "{by_name}");
    let by_id = session
        .call(
            "anima_device_delete",
            json!({ "device": id, "confirm": "yes" }),
        )
        .await;
    assert_eq!(by_id["isError"], true, "{by_id}");
    let text = by_id["content"][0]["text"].as_str().unwrap_or_default();
    assert!(text.contains("Nothing was deleted"), "{text}");
    session.finish().await;
    let operations: Vec<String> = hub.seen().into_iter().map(|seen| seen.operation).collect();
    assert!(
        !operations.contains(&"DeviceDelete".to_owned()),
        "{operations:?}"
    );
    assert!(
        !operations.contains(&"DeviceList".to_owned()),
        "a name is checked first"
    );
}
