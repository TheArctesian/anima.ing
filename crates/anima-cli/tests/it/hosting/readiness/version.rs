use serde_json::Value;

use super::{
    API_KEY, Anima, Desk, FakeHub, TOOL, assert_reads, cli, data, device_id, fixture, hub, json,
    seed,
};

#[tokio::test]
async fn h130_cli_never_offers_a_stale_missing_or_invalid_version_as_current() {
    let scene = fixture();
    for (index, expected) in [(0, "observed"), (1, "unavailable"), (3, "not_reported")] {
        let machine = &scene["machines"][index];
        let hub = FakeHub::start().await;
        seed(&hub, &scene, machine, false);
        let answer = cli(&hub, "readiness", machine).await;
        assert_eq!(answer["daemonVersion"]["state"], expected);
        if index == 1 {
            assert_eq!(answer["daemonVersion"]["code"], "DAEMON_STALE");
            assert!(answer["daemonVersion"]["value"].is_null());
        }
        assert_reads(&hub, machine, false);
    }
    let mut machine = scene["machines"][0].clone();
    machine["device"]["daemonVersion"] = json!("2.3.4\nforged");
    let hub = FakeHub::start().await;
    seed(&hub, &scene, &machine, false);
    let answer = cli(&hub, "readiness", &machine).await;
    assert_eq!(answer["daemonVersion"]["code"], "INVALID_VERSION");
    assert!(!answer.to_string().contains("forged"));
}

#[tokio::test]
async fn h130_wrong_machine_version_is_withheld_without_losing_the_other_observations() {
    let scene = fixture();
    let atlas = &scene["machines"][0];
    let peer = &scene["machines"][4]["device"];
    let agents = hub().await;
    agents.answer("HostingDaemonVersion", data(json!({"device":peer})));
    seed(&agents, &scene, atlas, false);
    let desk = Desk::new();
    let (mut session, _) = desk.start(&agents, API_KEY, &[]).await;
    let called = session
        .call(TOOL, json!({"device": device_id(atlas)}))
        .await;
    let result = &called["structuredContent"]["readiness"];
    assert_eq!(result["daemonVersion"]["code"], "NOT_FOUND");
    assert!(!called.to_string().contains("1.2.3-rc.1"));
    assert_eq!(result["docker"], atlas["docker"]);
    assert_eq!(result["composeAdvertisement"]["value"], true);
    session.finish().await;
    assert_reads(&agents, atlas, true);
}

#[tokio::test]
async fn h130_uses_the_version_reads_own_stale_flag() {
    let scene = fixture();
    for (index, state) in [(0, "unavailable"), (1, "observed")] {
        let machine = &scene["machines"][index];
        let mut latest = machine["device"].clone();
        latest["metricsStale"] = json!(index == 0);
        let terminal = FakeHub::start().await;
        terminal.answer("HostingDaemonVersion", data(json!({"device": latest})));
        seed(&terminal, &scene, machine, false);
        let answer = cli(&terminal, "readiness", machine).await;
        assert_eq!(answer["metricsStale"], machine["device"]["metricsStale"]);
        assert_eq!(answer["daemonVersion"]["state"], state);
    }
}

/// The readiness table of `machine`, which must succeed.
async fn printed(hub: &FakeHub, machine: &Value) -> String {
    let result = Anima::new()
        .with("ANIMA_TOKEN", API_KEY)
        .run(&[
            "hosting",
            "readiness",
            device_id(machine),
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(result.code, 0, "{result:?}");
    result.stdout
}

#[tokio::test]
async fn h223_cli_and_mcp_name_what_a_stale_daemon_waits_for_beside_its_version() {
    let mut scene = fixture();
    scene["machines"][1]["device"]["daemonNeed"] = json!("KEYCHAIN");
    let birch = &scene["machines"][1];
    let terminal = FakeHub::start().await;
    seed(&terminal, &scene, birch, false);
    let answer = cli(&terminal, "readiness", birch).await;
    assert_eq!(answer["daemonVersion"]["code"], "DAEMON_STALE");
    assert_eq!(answer["daemonNeed"], "KEYCHAIN");
    assert_reads(&terminal, birch, false);

    let terminal = FakeHub::start().await;
    seed(&terminal, &scene, birch, false);
    let table = printed(&terminal, birch).await;
    let version = table.find("DAEMON_STALE").expect("the stale version row");
    let need = table
        .find("Daemon needs")
        .expect("the need row beside the version");
    assert!(version < need && need < table.find("Daemon probe").expect("the probe row"));
    assert!(
        table.contains("a person to allow it in the Keychain"),
        "{table}"
    );

    let agents = hub().await;
    seed(&agents, &scene, birch, false);
    let desk = Desk::new();
    let (mut session, _) = desk.start(&agents, API_KEY, &[]).await;
    let called = session
        .call(TOOL, json!({"device": device_id(birch)}))
        .await;
    assert_eq!(called["structuredContent"]["readiness"], answer);
    session.finish().await;
}

#[tokio::test]
async fn h223_a_fresh_report_or_a_daemon_with_no_need_shows_no_need() {
    let mut scene = fixture();
    scene["machines"][0]["device"]["daemonNeed"] = json!("KEYCHAIN");
    for (index, version) in [(0, "observed"), (1, "unavailable")] {
        let machine = &scene["machines"][index];
        let terminal = FakeHub::start().await;
        seed(&terminal, &scene, machine, false);
        let answer = cli(&terminal, "readiness", machine).await;
        assert_eq!(answer["daemonVersion"]["state"], version);
        assert!(answer["daemonNeed"].is_null(), "{answer}");
        let terminal = FakeHub::start().await;
        seed(&terminal, &scene, machine, false);
        assert!(!printed(&terminal, machine).await.contains("Daemon needs"));
    }
}
