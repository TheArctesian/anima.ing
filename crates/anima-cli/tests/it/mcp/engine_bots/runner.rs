//! The tool `anima_code_runner` (K12 Section 12, TH215, MCP-004): a read that any session lists.

use serde_json::{Value, json};

use crate::kit::fake_hub::data;
use crate::mcp::engine::structured;
use crate::mcp::session::{API_KEY, Desk, LOGIN_TOKEN, hub};

fn runner(state: &str) -> Value {
    json!({
        "state": state, "version": "0.9.3", "slots": 2, "activeRuns": 0,
        "programs": [{ "program": "codex", "version": "0.71.0", "installed": true }],
        "memoryMib": 4096, "processors": 2.0, "seenAt": "2026-12-08T10:00:00Z",
        "egress": "RESTRICTED",
    })
}

#[tokio::test]
async fn th215_code_runner_is_a_read_tool_that_gives_the_k1_fields() {
    let hub = hub().await;
    hub.answer(
        "HubRunnerRead",
        data(json!({ "hubRunner": runner("DOWN") })),
    );
    for token in [LOGIN_TOKEN, API_KEY] {
        let mut session = Desk::new().start(&hub, token, &[]).await.0;
        let names = session.tool_names().await;
        assert!(
            names.iter().any(|name| name == "anima_code_runner"),
            "{token}"
        );
        let answer = session.call("anima_code_runner", json!({})).await;
        assert_eq!(structured(&answer)["runner"], runner("DOWN"));
        session.finish().await;
    }
}

#[tokio::test]
async fn th215_code_runner_refuses_an_argument_before_the_hub() {
    let hub = hub().await;
    let mut session = Desk::new().start(&hub, LOGIN_TOKEN, &[]).await.0;
    let answer = session
        .call("anima_code_runner", json!({ "path": "/" }))
        .await;
    assert_eq!(answer["isError"], true, "{answer}");
    assert!(
        hub.seen()
            .iter()
            .all(|seen| seen.operation != "HubRunnerRead")
    );
    session.finish().await;
}
