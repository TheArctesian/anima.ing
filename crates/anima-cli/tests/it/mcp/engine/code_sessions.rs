//! The change tools of Code (TH211, Section 6.16.1, OD-THR152 A): an agent with a WRITE key may
//! import, forget and start a new session, and prompt and stop a thread. No tool answers a
//! request, reads the content of a session or continues a session.

use serde_json::{Value, json};

use super::{sent, structured};
use crate::kit::fake_hub::data;
use crate::mcp::session::{API_KEY, Desk, hub};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";
const SESSION: &str = "0190a000-0000-7000-800a-0000000000a1";
const THREAD: &str = "0190a000-0000-7000-8009-0000000000f1";
const LAUNCH: &str = "0190a000-0000-7000-800b-0000000000b1";
const TOOLS: [&str; 5] = [
    "anima_code_session_import",
    "anima_code_session_forget",
    "anima_code_session_start",
    "anima_code_thread_prompt",
    "anima_code_thread_stop",
];

fn receipt() -> Value {
    json!({ "command": "0190a000-0000-7000-800c-0000000000c1", "state": "waiting",
            "cause": null })
}

#[tokio::test]
async fn th211_od_thr152_no_code_tool_answers_reads_content_or_continues_a_session() {
    let hub = hub().await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--allow-write"]).await;
    let listed = session.request("tools/list", json!({})).await;
    let tools = listed["tools"].as_array().expect("tools");
    for name in TOOLS {
        assert!(tools.iter().any(|tool| tool["name"] == name), "{name}");
    }
    for tool in tools {
        let name = tool["name"].as_str().unwrap_or_default();
        assert!(
            !["answer", "reply", "continue", "content"]
                .iter()
                .any(|word| name.contains(word)),
            "{name}"
        );
        let fields = tool["inputSchema"]["properties"].as_object();
        for field in fields.into_iter().flat_map(|fields| fields.keys()) {
            assert!(
                !["continue", "resume", "decision", "answer"]
                    .iter()
                    .any(|word| field.to_lowercase().contains(word)),
                "{name} takes {field}"
            );
        }
    }
    let start = tools
        .iter()
        .find(|tool| tool["name"] == "anima_code_session_start")
        .expect("the start tool");
    let mut fields: Vec<&String> = start["inputSchema"]["properties"]
        .as_object()
        .expect("properties")
        .keys()
        .collect();
    fields.sort();
    assert_eq!(
        fields,
        [
            "access",
            "account",
            "any_device",
            "launch",
            "node",
            "program",
            "project",
            "prompt"
        ]
    );
    session.finish().await;
}

#[tokio::test]
async fn th211_a_write_key_imports_and_forgets_a_session_and_the_title_is_cleaned() {
    let hub = hub().await;
    hub.answer(
        "HubSessionImport",
        data(json!({ "importAgentSession": {
            "id": SESSION, "deviceId": DEVICE, "program": "codex", "sessionId": "rollout-1",
            "repository": "github.com/acme/app", "title": "Fix the login\u{1b}[31m",
            "importedAt": "2026-12-08T09:00:00Z", "listed": true } })),
    );
    hub.answer(
        "HubSessionForget",
        data(json!({ "removeAgentSessionImport": true })),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--allow-write"]).await;
    let imported = session
        .call("anima_code_session_import", json!({ "session": SESSION }))
        .await;
    let row = &structured(&imported)["session"];
    assert_eq!(row["id"], SESSION);
    assert_eq!(row["imported"], "2026-12-08T09:00:00Z");
    assert!(!row["title"].as_str().unwrap().contains('\u{1b}'));
    assert_eq!(sent(&hub, "HubSessionImport")[0]["reference"], SESSION);
    let forgotten = session
        .call("anima_code_session_forget", json!({ "session": SESSION }))
        .await;
    assert_eq!(structured(&forgotten)["removed"], true);
    session.finish().await;
}

#[tokio::test]
async fn th211_start_sends_a_new_session_on_the_node_and_never_continues_one() {
    let hub = hub().await;
    hub.answer(
        "HubSessionStart",
        data(json!({ "startAgentSession": {
            "launch": LAUNCH, "state": "queued", "cause": null, "thread": null,
            "binding": "waiting", "firstCommand": "0190a000-0000-7000-800c-0000000000c1" } })),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--allow-write"]).await;
    let answer = session
        .call(
            "anima_code_session_start",
            json!({ "node": DEVICE, "program": "claude_code", "project": "github.com/acme/app",
                    "prompt": "Fix the tests.", "launch": LAUNCH }),
        )
        .await;
    assert_eq!(structured(&answer)["start"]["state"], "queued");
    let input = &sent(&hub, "HubSessionStart")[0]["input"];
    assert_eq!(input["launch"], LAUNCH);
    assert_eq!(input["device"], DEVICE);
    assert_eq!(input["program"], "claude_code");
    assert!(input["continues"].is_null(), "{input}");
    assert!(input["folder"].is_null(), "{input}");
    assert_eq!(input["hubLoad"], false);

    let refused = session
        .call(
            "anima_code_session_start",
            json!({ "node": DEVICE, "program": "codex", "project": "github.com/acme/app",
                    "prompt": "x", "continues": SESSION }),
        )
        .await;
    assert_eq!(refused["isError"], true, "{refused}");
    assert_eq!(sent(&hub, "HubSessionStart").len(), 1);
    session.finish().await;
}

#[tokio::test]
async fn od_thr152_r_codev6k_a_write_key_prompts_and_stops_a_thread_by_its_id() {
    let hub = hub().await;
    hub.answer(
        "RemotePrompt",
        data(json!({ "sendAgentThreadPrompt": receipt() })),
    );
    hub.answer("RemoteStop", data(json!({ "stopAgentThread": receipt() })));
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--allow-write"]).await;
    let prompted = session
        .call(
            "anima_code_thread_prompt",
            json!({ "thread": THREAD, "prompt": "Run the tests again." }),
        )
        .await;
    assert_eq!(structured(&prompted)["command"]["state"], "waiting");
    let input = &sent(&hub, "RemotePrompt")[0]["input"];
    assert_eq!(input["thread"], THREAD);
    assert!(
        uuid::Uuid::parse_str(input["command"].as_str().unwrap()).is_ok(),
        "{input}"
    );
    let stopped = session
        .call("anima_code_thread_stop", json!({ "thread": THREAD }))
        .await;
    assert_eq!(structured(&stopped)["command"]["state"], "waiting");
    let input = &sent(&hub, "RemoteStop")[0]["input"];
    assert_eq!(input["thread"], THREAD);
    assert_eq!(input["kind"], "interrupt");
    assert!(
        input["target"].is_null(),
        "an agent sends no process: {input}"
    );
    let refused = session
        .call(
            "anima_code_thread_stop",
            json!({ "thread": THREAD, "process": "p-1" }),
        )
        .await;
    assert_eq!(refused["isError"], true, "{refused}");
    session.finish().await;
}

#[tokio::test]
async fn thr_291_the_start_tool_takes_any_device_in_place_of_a_node() {
    let hub = hub().await;
    hub.answer(
        "HubSessionStart",
        data(json!({ "startAgentSession": {
            "launch": LAUNCH, "state": "queued", "cause": null, "thread": null,
            "binding": "waiting", "firstCommand": "0190a000-0000-7000-800c-0000000000c1" } })),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--allow-write"]).await;
    for refused in [
        json!({ "node": DEVICE, "any_device": true, "program": "codex",
                "project": "github.com/acme/app", "prompt": "x" }),
        json!({ "program": "codex", "project": "github.com/acme/app", "prompt": "x" }),
    ] {
        let answer = session.call("anima_code_session_start", refused).await;
        assert_eq!(answer["isError"], true, "{answer}");
    }
    assert_eq!(sent(&hub, "HubSessionStart").len(), 0);
    let answer = session
        .call(
            "anima_code_session_start",
            json!({ "any_device": true, "program": "claude_code",
                    "project": "github.com/acme/app", "prompt": "Fix the tests." }),
        )
        .await;
    assert_eq!(structured(&answer)["start"]["state"], "queued");
    let input = &sent(&hub, "HubSessionStart")[0]["input"];
    assert_eq!(input["anyDevice"], true, "{input}");
    assert!(input["device"].is_null(), "{input}");
    assert!(input["folder"].is_null(), "{input}");
    assert_eq!(input["hubLoad"], false, "{input}");
    session.finish().await;
}
