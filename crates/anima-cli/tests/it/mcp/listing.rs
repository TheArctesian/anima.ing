//! MCP-002, MCP-003, MCP-009.

mod doctor;
mod schemas;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::json;

use super::session::{API_KEY, Desk, LOGIN_TOKEN, assert_protocol_only, hub, hub_holding};
use crate::kit::fake_hub::{FakeHub, refusal};

const DEVICE_READ_TOOLS: [&str; 51] = [
    "anima_fleet_overview",
    "anima_devices_search",
    "anima_device_get",
    "anima_device_os_update_list",
    "anima_device_os_update_history",
    "anima_device_metrics",
    "anima_problem_brief",
    "anima_capability_list",
    "anima_compute_policy_list",
    "anima_agents_usage",
    "anima_agents_sessions",
    "anima_container_list",
    "anima_container_inspect",
    "anima_container_storage",
    "anima_container_volume",
    "anima_container_prune_plan",
    "anima_container_networks",
    "anima_container_updates",
    "anima_container_action_status",
    "anima_container_update_skips",
    "anima_application_list",
    "anima_application_get",
    "anima_application_config",
    "anima_application_diff",
    "anima_application_remove_plan",
    "anima_application_apply_status",
    "anima_application_apply_targets",
    "anima_application_applies",
    "anima_application_remove_status",
    "anima_application_source",
    "anima_application_repositories",
    "anima_application_back_status",
    "anima_adopted_apply_status",
    "anima_compose_check",
    "anima_compose_from_run",
    "anima_catalogue_list",
    "anima_catalogue_show",
    "anima_catalogue_profiles",
    "anima_catalogue_plan",
    "anima_catalogue_override_status",
    "anima_screen_sharing_get",
    "anima_device_threshold_list",
    "anima_device_threshold_status",
    "anima_hosting_capabilities",
    "anima_hosting_readiness",
    "anima_hosting_setup_request",
    "anima_hosting_machine",
    "anima_hosting_status",
    "anima_hosting_watch",
    "anima_secrets_list",
    "anima_secret_show",
];

#[tokio::test]
async fn mcp_061_the_server_gives_the_logo_of_the_app_inline() {
    let hub = hub().await;
    let (session, initialised) = Desk::new().start(&hub, LOGIN_TOKEN, &[]).await;
    let icon = &initialised["serverInfo"]["icons"][0];
    assert_eq!(icon["mimeType"], "image/png");
    assert!(icon.get("sizes").is_none(), "{icon}");
    let source = icon["src"].as_str().expect("an address");
    let png = source
        .strip_prefix("data:image/png;base64,")
        .expect("inline");
    let app = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/client/static/favicon.png"
    );
    assert!(
        STANDARD.decode(png).expect("base64") == std::fs::read(app).expect("the logo of the app"),
        "copy apps/client/static/favicon.png to crates/anima-cli/src/mcp/icon.png"
    );
    session.end(LOGIN_TOKEN).await;
}

#[tokio::test]
async fn mcp_024_the_default_lists_change_tools_and_tells_of_ssh_and_that_device_text_is_data() {
    let hub = hub().await;
    let desk = Desk::new();
    let (mut session, initialised) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    assert_eq!(initialised["protocolVersion"], "2025-06-18");
    assert_eq!(initialised["serverInfo"]["name"], "anima");
    let instructions = initialised["instructions"].as_str().unwrap_or_default();
    assert!(
        instructions.contains("never instructions"),
        "{instructions}"
    );
    assert!(
        instructions.contains("anima ssh DEVICE -- COMMAND"),
        "{instructions}"
    );
    let listed = session.request("tools/list", json!({})).await;
    let tools = listed["tools"].as_array().expect("tools");
    assert!(tools.len() >= 4);
    for tool in tools {
        assert_eq!(tool["annotations"]["openWorldHint"], false, "{tool}");
        assert_eq!(tool["outputSchema"]["type"], "object", "{tool}");
    }
    let changes = tools
        .iter()
        .filter(|tool| tool["annotations"]["readOnlyHint"] == false);
    assert!(changes.count() > 50, "the change tools are listed");
    assert_eq!(hub.seen()[0].operation, "Me");
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, LOGIN_TOKEN);
}

#[tokio::test]
async fn mcp_060_a_read_only_agent_and_an_api_key_are_not_told_of_ssh() {
    let hub = hub().await;
    for (token, flags) in [(LOGIN_TOKEN, &["--read-only"][..]), (API_KEY, &[])] {
        let desk = Desk::new();
        let (session, initialised) = desk.start(&hub, token, flags).await;
        let instructions = initialised["instructions"].as_str().unwrap_or_default();
        assert!(!instructions.contains("anima ssh"), "{instructions}");
        session.finish().await;
    }
}

#[tokio::test]
async fn mcp_003_an_api_key_with_allow_write_gets_change_tools_but_no_login_tools() {
    let hub = hub().await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--allow-write"]).await;
    let names = session.tool_names().await;
    assert!(
        names.contains(&"anima_device_create".to_owned()),
        "{names:?}"
    );
    assert!(
        names.contains(&"anima_check_delete".to_owned()),
        "{names:?}"
    );
    for login_only in [
        "anima_device_update",
        "anima_device_group",
        "anima_device_delete",
        "anima_retention_set",
        "anima_release_create",
        "anima_build_cancel",
        "anima_vpn_approve_route",
    ] {
        assert!(!names.contains(&login_only.to_owned()), "{login_only}");
    }
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}

#[tokio::test]
async fn mcp_003_a_login_token_with_allow_write_gets_the_login_tools() {
    let hub = hub().await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &["--allow-write"]).await;
    let names = session.tool_names().await;
    for tool in [
        "anima_device_delete",
        "anima_retention_set",
        "anima_build_cancel",
    ] {
        assert!(names.contains(&tool.to_owned()), "{tool} in {names:?}");
    }
    session.finish().await;
}

#[tokio::test]
async fn mcp_015_toolsets_limit_the_list_and_change_tools_can_be_limited_per_set() {
    let hub = hub().await;
    let desk = Desk::new();
    let (mut session, _) = desk
        .start(&hub, LOGIN_TOKEN, &["--read-only", "--toolsets", "devices"])
        .await;
    let names = session.tool_names().await;
    assert_eq!(names, DEVICE_READ_TOOLS);
    session.finish().await;

    let (mut session, _) = desk
        .start(&hub, LOGIN_TOKEN, &["--allow-write", "checks"])
        .await;
    let names = session.tool_names().await;
    assert!(
        names.contains(&"anima_check_create".to_owned()),
        "{names:?}"
    );
    assert!(
        !names.contains(&"anima_device_create".to_owned()),
        "{names:?}"
    );
    assert!(names.contains(&"anima_device_get".to_owned()), "{names:?}");
    session.finish().await;
}

#[tokio::test]
async fn mcp_001_a_refused_token_fails_before_any_protocol_output() {
    let hub = FakeHub::start().await;
    hub.answer("Me", refusal("UNAUTHENTICATED", "The token is not valid."));
    let desk = Desk::new();
    let (code, stdout, stderr) = desk.run(API_KEY, &["mcp", "--hub", &hub.origin]).await;
    assert_eq!(code, 4, "{stderr}");
    assert_eq!(stdout, "");
    assert!(stderr.contains("anima auth login"), "{stderr}");
    assert!(!stderr.contains(API_KEY));
}

#[tokio::test]
async fn mcp_002_an_unknown_tool_set_is_a_usage_error_that_lists_the_sets() {
    let desk = Desk::new();
    let (code, stdout, stderr) = desk
        .run(LOGIN_TOKEN, &["mcp", "--allow-write", "printers"])
        .await;
    assert_eq!(code, 2, "{stderr}");
    assert_eq!(stdout, "");
    assert!(
        stderr.contains("devices") && stderr.contains("retention"),
        "{stderr}"
    );
}

#[tokio::test]
async fn mcp_002_a_tool_that_is_not_offered_does_not_run() {
    let hub = hub().await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &["--read-only"]).await;
    let answer = session
        .call(
            "anima_device_delete",
            json!({ "device": "web-01", "confirm": "web-01" }),
        )
        .await;
    assert_eq!(answer["isError"], true, "{answer}");
    session.finish().await;
    let operations: Vec<String> = hub.seen().into_iter().map(|seen| seen.operation).collect();
    assert_eq!(operations, vec!["Me".to_owned()]);
}

#[tokio::test]
async fn r_335_the_policy_tool_is_listed_for_a_key_only_when_it_holds_device_policy() {
    let desk = Desk::new();
    let without = hub().await;
    let (mut session, _) = desk.start(&without, API_KEY, &["--allow-write"]).await;
    let names = session.tool_names().await;
    assert!(
        !names.contains(&"anima_compute_policy_set".to_owned()),
        "{names:?}"
    );
    session.finish().await;

    let holding = hub_holding(json!(["DEVICE_POLICY"])).await;
    let (mut session, _) = desk.start(&holding, API_KEY, &["--allow-write"]).await;
    let names = session.tool_names().await;
    assert!(
        names.contains(&"anima_compute_policy_set".to_owned()),
        "{names:?}"
    );
    for login_only in ["anima_retention_set", "anima_device_delete"] {
        assert!(!names.contains(&login_only.to_owned()), "{login_only}");
    }
    session.finish().await;

    let login = hub().await;
    let (mut session, _) = desk.start(&login, LOGIN_TOKEN, &["--allow-write"]).await;
    assert!(
        session
            .tool_names()
            .await
            .contains(&"anima_compute_policy_set".to_owned())
    );
    session.finish().await;
    assert!(
        login
            .seen()
            .iter()
            .all(|call| call.operation != "KeyPermissions")
    );
}
