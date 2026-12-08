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
        "id": "0190a000-0000-7000-8009-0000000000f1", "deviceId": DEVICE,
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
