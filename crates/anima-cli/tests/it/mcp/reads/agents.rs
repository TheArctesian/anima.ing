//! `anima_agents_threads` on a device reads the open question of a thread and answers nothing
//! (TH185, K10 6.5).

use serde_json::json;

use super::structured;
use crate::kit::fake_hub::data;
use crate::mcp::session::{API_KEY, Desk, hub};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";
const REQUEST: &str = "6d1c3f0e-8a42-4b6e-9a43-2d0f6c1b7e55";

#[tokio::test]
async fn th185_agents_threads_gives_the_open_question_cleaned_and_no_request_to_answer() {
    let hub = hub().await;
    let node = json!({
        "id": "0190a000-0000-7000-8009-0000000000f1", "deviceId": DEVICE, "onHub": false,
        "program": "claude_code", "state": "needs_you", "title": "Login fix",
        "startedAt": "2026-12-07T09:00:00Z", "activityAt": "2026-12-07T09:05:00Z",
        "repository": null,
        "question": { "request": REQUEST, "text": "Push fix/812-login?\u{1b}[31m",
                      "choices": ["Push only", "Push and mark ready"] },
    });
    hub.answer(
        "HubThreads",
        data(json!({ "agentThreads": {
            "nodes": [node], "pageInfo": { "hasNextPage": false, "endCursor": null } } })),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let answer = session
        .call("anima_agents_threads", json!({ "device": DEVICE }))
        .await;
    let question = &structured(&answer)["threads"][0]["question"];
    let text = question["text"].as_str().unwrap();
    assert!(
        text.starts_with("Push fix/812-login?") && !text.contains('\u{1b}'),
        "{text}"
    );
    assert_eq!(
        question["choices"],
        json!(["Push only", "Push and mark ready"])
    );
    assert!(
        !answer.to_string().contains(REQUEST),
        "the request ID left the hub"
    );
    let tools = session.tool_names().await;
    assert!(
        !tools
            .iter()
            .any(|name| name.contains("answer") || name.contains("reply")),
        "a tool answers a request: {tools:?}"
    );
    session.finish().await;
}

const SESSION: &str = "0190a000-0000-7000-800a-0000000000a1";
const PROMPT: &str = "SECRET-PROMPT-fix-the-login";

fn reference() -> serde_json::Value {
    json!({
        "id": SESSION, "deviceId": DEVICE, "program": "codex", "sessionId": "rollout-1",
        "repository": "anima.ing", "title": "Fix the login\u{1b}[31m",
        "startedAt": "2026-12-07T09:00:00Z", "activityAt": "2026-12-07T09:05:00Z",
        "importedAt": null, "listed": true,
    })
}

#[tokio::test]
async fn th201_thr_289_no_mcp_tool_returns_session_content_and_none_asks_the_hub_for_it() {
    let hub = hub().await;
    hub.answer(
        "HubSessionReferences",
        data(json!({ "agentSessionReferences": {
            "nodes": [reference()], "pageInfo": { "hasNextPage": true, "endCursor": "c1" } } })),
    );
    // The hub could give content: the tool must not ask for it.
    hub.answer(
        "HubSessionContent",
        data(json!({ "agentSessionContent": {
            "reference": reference(), "state": "READ", "more": false,
            "entries": [{ "sequence": "1", "content": { "text": PROMPT } }] } })),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let tools = session.tool_names().await;
    assert!(
        tools.iter().any(|name| name == "anima_code_sessions"),
        "{tools:?}"
    );

    let mut everything = String::new();
    for name in &tools {
        // Each read tool is called with no arguments; a tool that needs some answers an error.
        let answer = session.call(name, json!({})).await;
        everything.push_str(&answer.to_string());
    }
    assert!(
        !everything.contains(PROMPT),
        "session content reached a tool result"
    );
    assert!(
        hub.seen()
            .iter()
            .all(|request| request.operation != "HubSessionContent"),
        "an MCP tool asked the hub for the content of a session"
    );
    session.finish().await;
}

#[tokio::test]
async fn th201_code_sessions_lists_references_cleaned_with_a_cursor_and_no_session_id() {
    let hub = hub().await;
    hub.answer(
        "HubSessionReferences",
        data(json!({ "agentSessionReferences": {
            "nodes": [reference()], "pageInfo": { "hasNextPage": true, "endCursor": "c1" } } })),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let answer = session
        .call(
            "anima_code_sessions",
            json!({ "program": "codex", "project": "anima.ing", "limit": 5 }),
        )
        .await;
    let result = structured(&answer);
    let row = &result["sessions"][0];
    assert_eq!(row["id"], SESSION);
    assert_eq!(row["node"], DEVICE);
    assert_eq!(row["project"], "anima.ing");
    assert!(!row["title"].as_str().unwrap().contains('\u{1b}'));
    assert_eq!(result["next"], "c1");
    let asked = hub
        .seen()
        .into_iter()
        .find(|request| request.operation == "HubSessionReferences")
        .expect("a request");
    assert_eq!(asked.variables["program"], "codex");
    assert_eq!(asked.variables["first"], 5);
    session.finish().await;
}
