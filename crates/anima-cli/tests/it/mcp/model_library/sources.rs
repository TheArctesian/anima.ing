//! H95, the real CLI and MCP share the existing library writes and trust reads.

use serde_json::{Value, json};

use crate::kit::{
    Anima, Outcome,
    fake_hub::{FakeHub, data, refusal},
};
use crate::mcp::session::{API_KEY, Desk, LOGIN_TOKEN, hub};

const ADD: &str = "anima_model_add";
const SOURCES: &str = "anima_model_sources";
const APPROVED: &str = "Arbor/Fern-GGUF";
const UNAPPROVED: &str = "Elsewhere/Fern-GGUF";

async fn command(hub: &FakeHub, command: &[&str]) -> Outcome {
    let mut args = vec!["model"];
    args.extend(command);
    args.extend(["--json", "--hub", hub.origin.as_str()]);
    Anima::new()
        .with("ANIMA_TOKEN", LOGIN_TOKEN)
        .run(&args)
        .await
}

fn import_reads(hub: &FakeHub) -> Vec<Value> {
    hub.seen()
        .into_iter()
        .filter(|seen| seen.operation == "ModelAdd")
        .map(|seen| seen.variables)
        .collect()
}

#[tokio::test]
async fn h95_trusted_import_matches_and_never_queues_a_machine_download() {
    let hub = hub().await;
    hub.answer(
        "ModelAdd",
        data(json!({"addLibraryModel": {"name": "fern", "variants": [
            {"address": "fern:q4", "format": "GGUF", "sizeBytes": 4e9}
        ]}})),
    );
    let cli = command(&hub, &["add", APPROVED, "--name", "fern"]).await;
    assert_eq!(cli.code, 0, "{cli:?}");
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--allow-write"]).await;
    let result = session
        .call(ADD, json!({"repository": APPROVED, "name": "fern"}))
        .await;
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(result["structuredContent"]["model"], cli.json());
    assert_eq!(
        result["structuredContent"]["model"]["variants"][0]["address"],
        "fern:q4"
    );
    session.finish().await;

    let expected = json!({"repository": APPROVED, "name": "fern", "confirmUntrusted": false});
    assert_eq!(import_reads(&hub), [expected.clone(), expected]);
    let seen = hub.seen();
    assert!(seen.iter().all(|call| !call.query.contains("pullModel")));
    let mcp = seen
        .iter()
        .rev()
        .find(|call| call.operation == "ModelAdd")
        .expect("an MCP import");
    assert_eq!(mcp.actor.as_deref(), Some("agent"));
}

#[tokio::test]
async fn h95_mcp_keeps_write_gating_and_cannot_confirm_untrusted_imports() {
    let hub = hub().await;
    hub.answer(
        "ModelAdd",
        refusal("VALIDATION", "The publisher has not been approved."),
    );
    let desk = Desk::new();
    let (mut default, _) = desk.start(&hub, API_KEY, &["--read-only"]).await;
    assert!(!default.tool_names().await.iter().any(|tool| tool == ADD));
    default.finish().await;

    let (mut enabled, _) = desk.start(&hub, LOGIN_TOKEN, &["--allow-write"]).await;
    let blocked = enabled
        .call(
            ADD,
            json!({"repository": UNAPPROVED, "confirmUntrusted": true}),
        )
        .await;
    assert_eq!(blocked["isError"], true, "{blocked}");
    assert_eq!(import_reads(&hub), [] as [Value; 0]);
    let refused = enabled.call(ADD, json!({"repository": UNAPPROVED})).await;
    assert_eq!(refused["isError"], true, "{refused}");
    assert_eq!(
        import_reads(&hub),
        [json!({"repository": UNAPPROVED, "name": null, "confirmUntrusted": false})]
    );
    enabled.finish().await;
}

#[tokio::test]
async fn h95_approved_sources_match_the_cli_and_no_trust_change_is_exposed() {
    let hub = hub().await;
    hub.answer(
        "ModelSources",
        data(json!({"approvedModelSources": ["Arbor", "Mosaic"]})),
    );
    hub.answer(
        "ModelApproval",
        data(json!({"modelPublisherApproval": "BY_HAND"})),
    );
    let list = command(&hub, &["source", "list"]).await;
    let mode = command(&hub, &["source", "mode"]).await;
    assert_eq!([list.code, mode.code], [0, 0], "{list:?} {mode:?}");
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &["--allow-write"]).await;
    let result = session.call(SOURCES, json!({})).await;
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(
        result["structuredContent"],
        json!({"approvedSources": list.json(), "publisherApproval": mode.json()})
    );
    let tools = session.tool_names().await;
    for blocked in [
        "anima_model_source_add",
        "anima_model_publisher_approval_set",
        "anima_model_community_set",
    ] {
        assert!(!tools.iter().any(|tool| tool == blocked));
    }
    session.finish().await;
    assert!(
        hub.seen()
            .iter()
            .all(|call| !call.query.contains("mutation "))
    );
}
