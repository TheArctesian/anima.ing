//! H69 and H176. Setup guidance names the person whose switch the Hub actually reads for Hosting.
//!
//! These tests run the production CLI and MCP code against a synthetic Hub answer. The H176
//! answers assume that a Hub whose work switch is off lists no Compose advertisement for the
//! machine; the Hub test `h176_the_advertisement_follows_the_hub_switch_and_not_the_build_switch`
//! proves it.

use serde_json::Value;

use super::{
    API_KEY, Anima, Desk, FakeHub, assert_reads, cli, device_id, fixture, hub, json, seed,
};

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

/// H226, T8 of H176: with SSH on and a stored credential, a host key that is not accepted is the
/// one step. The Hub operator verifies the key before accepting it; SSH is not off, no credential
/// is missing, and the advertised machine gives its owner no Compose step.
#[tokio::test]
async fn h226_the_hub_operator_verifies_a_host_key_that_is_not_accepted() {
    let scene = fixture();
    let gum = &scene["machines"][6];
    let guide = guide(&scene, gum).await;
    assert_eq!(
        guide["steps"],
        json!([{
            "issue": "ssh_host_key_unaccepted",
            "owner": "hub_operator",
            "action": "Verify the device's host key before accepting it in SSH settings.",
            "path": format!("/devices/{}?tab=settings&section=ssh", device_id(gum)),
        }]),
        "{guide}"
    );
    assert!(guide["hostingLimit"].is_null(), "{guide}");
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

const LINUX_ONLY: &str = "Hosting takes container work only from Linux machines now.";

/// The issues of the guide's steps, in order.
fn issues(guide: &Value) -> Vec<&str> {
    let steps = guide["steps"].as_array().expect("setup steps");
    steps
        .iter()
        .filter_map(|step| step["issue"].as_str())
        .collect()
}

/// H227: the Hub keeps container work only from a claim from Linux, and K1 gives the operating
/// system of the device record, not of the claim. A record that is not Linux, Other included,
/// gives the machine owner no Compose step that they cannot follow.
#[tokio::test]
async fn h227_a_machine_that_is_not_linux_has_no_compose_step_for_its_owner() {
    for (os, expected, limit) in [
        ("LINUX", vec!["compose_not_advertised"], Value::Null),
        ("MACOS", vec![], json!(LINUX_ONLY)),
        ("OTHER", vec![], json!(LINUX_ONLY)),
    ] {
        let mut scene = fixture();
        scene["machines"][1]["device"]["os"] = json!(os);
        let guide = guide(&scene, &scene["machines"][1]).await;
        assert_eq!(guide["machine"]["os"], os);
        assert_eq!(issues(&guide), expected, "{guide}");
        assert_eq!(guide["hostingLimit"], limit, "{guide}");
    }
}

/// H227: only a claim from Linux puts a machine on the Compose list, so a listed machine has no
/// limit whatever its record says. The Hub switch step stays for a Mac, beside the limit.
#[tokio::test]
async fn h227_the_compose_list_outranks_the_record_and_the_hub_step_stays() {
    let mut scene = fixture();
    scene["machines"][0]["device"]["os"] = json!("OTHER");
    let listed = guide(&scene, &scene["machines"][0]).await;
    assert_eq!(listed["steps"], json!([]), "{listed}");
    assert!(listed["hostingLimit"].is_null(), "{listed}");

    scene["machines"][0]["device"]["os"] = json!("MACOS");
    scene["machines"][0]["composeAdvertisement"] = json!(false);
    scene["machines"][0]["device"]["work"]["onInHub"] = json!(false);
    let held = guide(&scene, &scene["machines"][0]).await;
    assert_eq!(issues(&held), ["work_off_in_hub"], "{held}");
    assert_eq!(held["hostingLimit"], LINUX_ONLY);
}

/// H227: the table gives the limit in the same words, and no machine-owner line.
#[tokio::test]
async fn h227_the_setup_table_gives_the_limit_and_no_owner_line() {
    let mut scene = fixture();
    scene["machines"][1]["device"]["os"] = json!("MACOS");
    let birch = &scene["machines"][1];
    let terminal = FakeHub::start().await;
    seed(&terminal, &scene, birch, false);
    let shown = Anima::new()
        .with("ANIMA_TOKEN", API_KEY)
        .run(&[
            "hosting",
            "setup",
            device_id(birch),
            "--hub",
            &terminal.origin,
        ])
        .await;
    assert_eq!(shown.code, 0, "{shown:?}");
    assert!(shown.stdout.contains(LINUX_ONLY), "{}", shown.stdout);
    assert!(!shown.stdout.contains("Machine owner"), "{}", shown.stdout);
}
