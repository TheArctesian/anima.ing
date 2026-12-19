//! H69 and H176. Setup guidance names the person whose switch the Hub actually reads for Hosting.
//!
//! These tests run the production CLI and MCP code against a synthetic Hub answer. The H176
//! answers assume that a Hub whose work switch is off lists no Compose advertisement for the
//! machine; the Hub test `h176_the_advertisement_follows_the_hub_switch_and_not_the_build_switch`
//! proves it.

use serde_json::Value;

use super::{API_KEY, Desk, FakeHub, assert_reads, cli, device_id, fixture, hub, json, seed};

/// The CLI guide for `machine`, after MCP gave the same guide and neither surface wrote.
async fn guide(scene: &Value, machine: &Value) -> Value {
    let id = device_id(machine);
    let terminal = FakeHub::start().await;
    seed(&terminal, scene, machine, false);
    let guide = cli(&terminal, "setup", machine).await;
    assert_eq!(guide["machine"]["deviceId"], id);
    assert_reads(&terminal, machine, false);

    let desk = Desk::new();
    let agents = hub().await;
    seed(&agents, scene, machine, false);
    let (mut session, _) = desk.start(&agents, API_KEY, &[]).await;
    let answer = session
        .call("anima_hosting_setup_request", json!({ "device": id }))
        .await;
    assert_eq!(answer["structuredContent"], guide, "{answer}");
    session.finish().await;
    assert_reads(&agents, machine, true);
    guide
}

#[tokio::test]
async fn h69_cli_and_mcp_point_to_the_same_owner_and_machine_without_writes() {
    let scene = fixture();
    let cedar = &scene["machines"][2];
    let id = device_id(cedar);
    let guide = guide(&scene, cedar).await;
    let ssh = &guide["steps"][0];
    assert_eq!(ssh["issue"], "ssh_credential_missing");
    assert_eq!(ssh["owner"], "hub_operator");
    assert_eq!(
        ssh["path"],
        format!("/devices/{id}?tab=settings&section=ssh")
    );
    let compose = &guide["steps"][1];
    assert_eq!(compose["issue"], "compose_not_advertised");
    assert_eq!(compose["owner"], "machine_owner");
    assert!(compose["path"].is_null());
}

#[tokio::test]
async fn h176_the_hub_switch_and_not_the_machine_owner_explains_a_missing_advertisement() {
    let mut scene = fixture();
    scene["machines"][0]["composeAdvertisement"] = json!(false);
    scene["machines"][0]["device"]["work"] =
        json!({"onAtMachine": true, "onInHub": false, "heldOffUntil": null});
    let atlas = &scene["machines"][0];
    let guide = guide(&scene, atlas).await;
    assert_eq!(
        guide["machine"]["composeAdvertisement"],
        json!({"state": "observed", "value": false})
    );
    let steps = guide["steps"].as_array().expect("setup steps");
    assert_eq!(steps.len(), 1, "{guide}");
    assert_eq!(steps[0]["issue"], "work_off_in_hub");
    assert_eq!(steps[0]["owner"], "hub_operator");
    // H229: the Work card of the Overview tab holds the switch Takes work. The client test
    // `H229: opened at #overview-work ...` of the device page proves that this target holds it.
    assert_eq!(
        steps[0]["path"],
        format!("/devices/{}#overview-work", device_id(atlas))
    );
}

#[tokio::test]
async fn h176_a_build_switch_off_at_the_machine_is_no_hosting_step() {
    let mut scene = fixture();
    scene["machines"][0]["device"]["work"]["onAtMachine"] = json!(false);
    let atlas = &scene["machines"][0];
    let guide = guide(&scene, atlas).await;
    assert_eq!(guide["machine"]["work"]["onAtMachine"], false);
    assert_eq!(
        guide["machine"]["composeAdvertisement"],
        json!({"state": "observed", "value": true})
    );
    assert_eq!(guide["steps"], json!([]), "{guide}");
}
