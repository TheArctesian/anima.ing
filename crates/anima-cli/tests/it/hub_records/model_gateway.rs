//! `anima gateway` and its tool (MGW-016, MGW-022).

use serde_json::{Value, json};

use crate::{
    kit::fake_hub::FakeHub,
    mcp::session::{API_KEY, Desk, hub},
};

const TOKEN: &str = "login-token-for-gateway-tests";
const KEY: &str = "sk-only-for-this-test";

fn upstream() -> Value {
    json!({ "name": "example", "kind": "OPENAI_COMPATIBLE", "place": "https://api.example.com/v1/",
            "models": ["org/big-coder"], "connectedAt": "2026-12-31T09:00:00Z" })
}

fn answers(hub: &FakeHub) {
    hub.answer_fields([
        ("GatewayUpstreams", "modelUpstreams", json!([upstream()])),
        ("GatewayConnect", "connectModelUpstream", upstream()),
        (
            "GatewayCatalogue",
            "modelUpstreamCatalogue",
            json!(["org/big-coder"]),
        ),
        (
            "GatewayOffer",
            "setModelUpstreamModels",
            json!({ "models": ["small"] }),
        ),
        (
            "GatewayDisconnect",
            "disconnectModelUpstream",
            json!("example"),
        ),
    ]);
}

#[tokio::test]
async fn mgw_016_connect_reads_the_key_from_standard_input_and_prints_none() {
    let hub = FakeHub::start().await;
    answers(&hub);
    let line = "gateway connect example --url https://api.example.com/v1 --from-file - --yes";
    let run = (hub.operator(TOKEN))
        .run_with_input(line, &format!("{KEY}\n"))
        .await;
    run.succeeds();
    assert!(!run.stdout.contains(KEY) && !run.stderr.contains(KEY));
    let wanted = json!({
        "name": "example", "kind": "OPENAI_COMPATIBLE", "place": "https://api.example.com/v1",
        "key": KEY, "agreed": true,
    });
    assert_eq!(hub.sent("GatewayConnect")["input"], wanted);
}

#[tokio::test]
async fn mgw_022_connect_sends_nothing_when_nobody_agreed() {
    let hub = FakeHub::start().await;
    answers(&hub);
    let line = "gateway connect example --bedrock us-east-1 --from-file -";
    let run = hub.operator(TOKEN).run_with_input(line, KEY).await;
    assert_eq!(run.code, 2, "{}", run.stderr);
    assert_eq!(hub.operations(), Vec::<String>::new());
}

#[tokio::test]
async fn mgw_019_connect_takes_exactly_one_place() {
    let hub = FakeHub::start().await;
    for line in [
        "gateway connect example --yes",
        "gateway connect example --anthropic --foundry my-team --yes",
    ] {
        let run = hub.operator(TOKEN).run(line).await;
        assert_eq!(run.code, 2, "{}", run.stderr);
    }
}

#[tokio::test]
async fn mgw_016_the_commands_list_search_choose_and_disconnect() {
    let hub = FakeHub::start().await;
    answers(&hub);
    let operator = hub.operator(TOKEN);
    let listed = operator.run("gateway list").await;
    listed.succeeds();
    assert!(listed.stdout.contains("example"), "{}", listed.stdout);
    let found = operator.run("gateway models example coder").await;
    found.succeeds();
    assert!(found.stdout.contains("org/big-coder"), "{}", found.stdout);
    let asked = json!({ "name": "example", "search": "coder" });
    assert_eq!(hub.sent("GatewayCatalogue"), asked);
    operator.run("gateway offer example small").await.succeeds();
    let asked = json!({ "name": "example", "models": ["small"] });
    assert_eq!(hub.sent("GatewayOffer"), asked);
    let line = "gateway disconnect example --yes";
    operator.run(line).await.succeeds();
    assert_eq!(hub.sent("GatewayDisconnect"), json!({ "name": "example" }));
}

#[tokio::test]
async fn mgw_016_an_agent_lists_the_providers_and_has_no_tool_to_connect_one() {
    let hub = hub().await;
    answers(&hub);
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let mut names = session.tool_names().await;
    names.retain(|name| name.starts_with("anima_gateway_"));
    assert_eq!(names, ["anima_gateway_list"]);
    let listed = session.call("anima_gateway_list", json!({})).await;
    let first = &listed["structuredContent"]["providers"][0];
    assert_eq!(first["models"], json!(["org/big-coder"]), "{listed}");
    session.finish().await;
}

#[tokio::test]
async fn mgw_015_setup_shows_settings_that_name_the_key_and_never_hold_it() {
    let hub = FakeHub::start().await;
    hub.answer_fields([
        ("GatewayUpstreams", "modelUpstreams", json!([upstream()])),
        (
            "ModelAddressModels",
            "modelAddressModels",
            json!([{ "id": "qwen", "created": 1, "anima": {
                "alias": null, "capabilities": ["chat"], "contextLength": 4096, "variants": [] } }]),
        ),
    ]);
    let operator = hub.operator(TOKEN);
    for (program, wanted) in [
        ("opencode", r#""baseURL": "http://127.0.0.1:7342/v1""#),
        ("pi", r#""contextWindow": 4096"#),
        ("codex", r#"model = "example/org/big-coder""#),
        ("claude-code", "ANTHROPIC_MODEL=example/org/big-coder"),
        ("t3-code", "anima/qwen"),
    ] {
        let run = operator.run(&format!("gateway setup {program}")).await;
        run.succeeds();
        assert!(run.stdout.contains(wanted), "{program}: {}", run.stdout);
        assert!(run.stdout.contains("anima model key show"), "{program}");
    }
    let refused = operator.run("gateway setup codex --model qwen").await;
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    // The command never asks the hub for the key itself.
    assert!(!hub.operations().contains(&"RevealModelKey".to_owned()));
}
