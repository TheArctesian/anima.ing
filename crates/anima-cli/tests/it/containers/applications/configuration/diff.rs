use super::*;

const DIFF: &str = "anima_application_diff";
const VERSION: &str = "0190a000-0000-7000-8002-000000000021";
const MAX: &str = "18446744073709551615";

fn proposal() -> Value {
    json!({"applicationId":APPLICATION,"deviceId":DEVICE,"version":VERSION,
        "service":"worker","restart":"ON_FAILURE","failureLimit": MAX})
}

#[tokio::test]
async fn h89_diff_cli_and_mcp_use_only_exact_reads() {
    let hub = hub_holding(json!(["APPLICATION_CONFIGURATION"])).await;
    hub.answer(QUERY, observation((DEVICE, "0")));
    let cli = Anima::new()
        .with("ANIMA_TOKEN", API_KEY)
        .run(&[
            "application",
            "diff",
            APPLICATION,
            "--device",
            DEVICE,
            "--version",
            VERSION,
            "--service",
            "worker",
            "--restart",
            "ON_FAILURE",
            "--failure-limit",
            MAX,
            "--hub",
            &hub.origin,
            "--json",
        ])
        .await;
    assert_eq!(cli.code, 0, "{cli:?}");
    assert_eq!(cli.json()["after"]["failureLimit"], MAX);
    assert_eq!(cli.json()["before"]["failureLimit"], "0");
    assert_eq!(cli.json()["changed"], true);
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--read-only"]).await;
    let result = session.call(DIFF, proposal()).await;
    assert_eq!(result["structuredContent"], cli.json(), "{result}");
    for mode in ["NO", "ALWAYS", "UNLESS_STOPPED", "ON_FAILURE"] {
        let mut candidate = proposal();
        candidate["restart"] = json!(mode);
        candidate
            .as_object_mut()
            .expect("proposal object")
            .remove("failureLimit");
        let result = session.call(DIFF, candidate).await;
        assert_eq!(result["structuredContent"]["changed"], true, "{result}");
    }
    let mut same = proposal();
    same["failureLimit"] = json!("0");
    assert_eq!(
        session.call(DIFF, same).await["structuredContent"]["changed"],
        false
    );
    session.finish().await;
    assert_exact_reads(&hub, 7);
}

fn assert_exact_reads(hub: &FakeHub, count: usize) {
    let calls = hub.seen();
    assert_eq!(
        calls.iter().filter(|call| call.operation == QUERY).count(),
        count
    );
    for call in calls {
        if call.operation == QUERY {
            assert_eq!(
                call.variables,
                json!({"applicationId":APPLICATION,"deviceId":DEVICE})
            );
            assert_projection(&call.query);
        } else {
            assert!(matches!(call.operation.as_str(), "Me" | "KeyPermissions"));
        }
    }
}

#[tokio::test]
async fn h89_diff_invalid_input_is_local_and_redacted() {
    let hub = hub_holding(json!(["APPLICATION_CONFIGURATION"])).await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--read-only"]).await;
    for (field, value) in [
        ("failureLimit", json!("18446744073709551616")),
        ("failureLimit", json!(1)),
        ("failureLimit", json!("01")),
        ("restart", json!("NO")),
        ("restart", json!(CANARY)),
        ("version", json!(CANARY)),
        ("service", json!("../worker")),
        (CANARY, json!(CANARY)),
    ] {
        let mut candidate = proposal();
        candidate[field] = value;
        let result = session.call(DIFF, candidate).await;
        assert_eq!(result["isError"], true, "{result}");
        assert!(!result.to_string().contains(CANARY));
    }
    session.finish().await;
    assert!(
        hub.seen()
            .iter()
            .all(|call| matches!(call.operation.as_str(), "Me" | "KeyPermissions"))
    );
}

#[tokio::test]
async fn h89_diff_discards_unverified_replies_and_equal_values_on_a_new_version() {
    let hub = hub_holding(json!(["APPLICATION_CONFIGURATION"])).await;
    let mut duplicate = observation((DEVICE, MAX));
    let services = &mut duplicate["data"]["managedApplicationConfig"]["recorded"]["services"];
    *services = json!([services[0], services[0]]);
    let mut stale = observation((DEVICE, MAX));
    stale["data"]["managedApplicationConfig"]["recorded"]["version"] = json!(OTHER);
    let mut missing = observation((DEVICE, MAX));
    missing["data"]["managedApplicationConfig"]["recorded"]["services"][0]["service"] =
        json!("other");
    let answers = [
        duplicate,
        stale,
        missing,
        observation((OTHER, MAX)),
        observation((DEVICE, "01")),
        data(json!({"managedApplicationConfig":null})),
        refusal("FORBIDDEN", "Permission denied."),
    ];
    let count = answers.len();
    for answer in answers {
        hub.answer(QUERY, answer);
    }
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--read-only"]).await;
    for _ in 0..count {
        let result = session.call(DIFF, proposal()).await;
        assert_eq!(result["isError"], true, "{result}");
        assert!(result.get("structuredContent").is_none());
        assert!(!result.to_string().contains(CANARY));
    }
    session.finish().await;
}

#[tokio::test]
async fn h89_diff_absent_policy_and_explicit_no_are_distinct() {
    let hub = hub_holding(json!(["APPLICATION_CONFIGURATION"])).await;
    for policy in [Value::Null, json!({"mode": "NO", "failureLimit":null})] {
        let mut answer = observation((DEVICE, "0"));
        answer["data"]["managedApplicationConfig"]["recorded"]["services"][0]["restartPolicy"] =
            policy;
        hub.answer(QUERY, answer);
    }
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--read-only"]).await;
    let candidate = json!({"applicationId":APPLICATION,"deviceId":DEVICE,"version":VERSION,
        "service":"worker","restart":"NO"});
    let absent = session.call(DIFF, candidate.clone()).await;
    assert_eq!(absent["structuredContent"]["changed"], true);
    assert_eq!(absent["structuredContent"]["before"], Value::Null);
    let explicit = session.call(DIFF, candidate).await;
    assert_eq!(explicit["structuredContent"]["changed"], false);
    session.finish().await;
}

#[tokio::test]
async fn h89_diff_needs_the_configuration_permission() {
    let hub = hub_holding(json!(["APPLICATION_HISTORY"])).await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--read-only"]).await;
    assert!(!session.tool_names().await.iter().any(|name| name == DIFF));
    assert_eq!(session.call(DIFF, proposal()).await["isError"], true);
    session.finish().await;
    assert!(
        hub.seen()
            .iter()
            .all(|call| matches!(call.operation.as_str(), "Me" | "KeyPermissions"))
    );
}
