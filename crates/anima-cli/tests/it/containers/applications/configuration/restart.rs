//! H139 distinguishes recorded exit policy from runtime health and availability.
use super::*;

fn with_services(services: Value) -> Value {
    let mut reply = observation((DEVICE, "3"));
    reply["data"]["managedApplicationConfig"]["recorded"]["services"] = services;
    reply
}

async fn summary(reply: Value) -> String {
    let hub = FakeHub::start().await;
    hub.answer(QUERY, reply);
    let output = cli(&hub, LOGIN_TOKEN, &[]).await;
    assert_eq!(output.code, 0, "{output:?}");
    assert!(
        output
            .stdout
            .contains("15 minutes (900 seconds, platform default, informational only)")
    );
    assert!(
        output
            .stdout
            .contains("Health status alone does not trigger a restart")
    );
    output.stdout
}

#[tokio::test]
async fn h139_exit_restart_depends_on_each_recorded_policy() {
    let mixed = with_services(json!([
        {"service":"worker","restartPolicy":{"mode":"ON_FAILURE","failureLimit":"3"}},
        {"service":"index","restartPolicy":{"mode":"NO","failureLimit":null}},
        {"service":"app","restartPolicy":{"mode":"UNLESS_STOPPED","failureLimit":null}},
        {"service":"sync","restartPolicy":{"mode":"ALWAYS","failureLimit":null}},
        {"service":"one","restartPolicy":{"mode":"ON_FAILURE","failureLimit":"1"}},
        {"service":"fallback","restartPolicy":{"mode":"ON_FAILURE","failureLimit":null}},
        {"service":"extra","restartPolicy":null}
    ]));
    let report = summary(mixed.clone()).await;
    for expected in [
        "On failure (up to 3 retries)",
        "No restart on exit",
        "Restart unless stopped",
        "Always restart on exit",
        "On failure (up to 1 retry)",
        "On failure (no limit declared)",
        "No declaration",
        "At least one service may restart",
    ] {
        assert!(report.contains(expected), "{report}");
    }
    parity(mixed, true).await;
}

#[tokio::test]
async fn h139_unknown_restart_evidence_is_distinct_from_explicit_no() {
    let unavailable = data(json!({"managedApplicationConfig":null}));
    let missing = with_services(json!([{"service":"app","restartPolicy":null}]));
    for reply in [unavailable, missing] {
        assert!(summary(reply.clone()).await.contains("Unknown."));
        parity(reply, false).await;
    }
    let disabled = with_services(json!([
        {"service":"app","restartPolicy":{"mode":"NO","failureLimit":null}}
    ]));
    assert!(
        summary(disabled.clone())
            .await
            .contains("disable restart on exit")
    );
    parity(disabled, false).await;
}

fn assert_tool_description(listed: &Value) {
    let tool = listed["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == TOOL)
        .unwrap();
    assert!(
        tool["description"]
            .as_str()
            .unwrap()
            .contains("informational")
    );
    let meaning = tool["outputSchema"]["properties"]["reliability"]["description"]
        .as_str()
        .unwrap();
    assert!(meaning.contains("at least one") && meaning.contains("missing evidence"));
}

async fn parity(reply: Value, enabled: bool) -> Value {
    let hub = hub_holding(json!(["APPLICATION_CONFIGURATION"])).await;
    hub.answer(QUERY, reply);
    let cli = cli(&hub, API_KEY, &["--json"]).await;
    assert_eq!(cli.code, 0, "{cli:?}");
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--read-only"]).await;
    let listed = session.request("tools/list", json!({})).await;
    assert_tool_description(&listed);
    let mcp = session
        .call(TOOL, json!({"applicationId":APPLICATION,"deviceId":DEVICE}))
        .await;
    assert_eq!(mcp["structuredContent"], cli.json());
    let ladder = &mcp["structuredContent"]["reliability"];
    assert_eq!(ladder["action"]["supervisorRestartsExit"], enabled);
    assert_eq!(ladder["activeFailover"], "health_check_restart");
    assert_eq!(ladder["methods"][0]["wired"], true);
    let description = ladder["methods"][0]["summary"].as_str().unwrap();
    assert!(description.contains("Health status alone does not trigger a restart"));
    assert!(description.contains("informational"));
    session.finish().await;
    cli.json()
}

#[tokio::test]
async fn h139_only_recorded_state_can_expose_declarations_or_enable_restart() {
    for state in ["RECONCILING", "UNAVAILABLE"] {
        let mut reply = observation((DEVICE, "3"));
        let row = &mut reply["data"]["managedApplicationConfig"];
        row["state"] = json!(state);
        row["recorded"]["services"][0]["service"] = json!("stale-service");
        let report = summary(reply.clone()).await;
        assert!(report.contains(state) && report.contains("Unknown."));
        assert!(!report.contains("stale-service"));
        let machine = parity(reply, false).await;
        assert_eq!(machine["configuration"]["state"], state);
        assert_eq!(machine["configuration"].get("recorded"), Some(&Value::Null));
        assert!(!machine.to_string().contains("stale-service"));
    }
}
