//! The tool `anima_code_accounts` (THR-341, THR-349, TH255, MCP-004): a read that any session lists,
//! with no computer of a copy, and no tool that changes an account.

use serde_json::json;

use crate::kit::fake_hub::data;
use crate::mcp::engine::structured;
use crate::mcp::session::{API_KEY, Desk, LOGIN_TOKEN, hub};

const DEVICE: &str = "0190a000-0000-7000-b000-0000000000aa";

#[tokio::test]
async fn thr_349_code_accounts_lists_each_account_and_names_no_computer() {
    let hub = hub().await;
    let account = json!({ "id": "a-1", "program": "codex", "label": "Work",
        "kind": "COMPUTER_COPY", "deviceId": DEVICE, "isDefault": true, "state": "WORKING",
        "failure": null, "lastWorkedAt": "2026-12-31T10:00:00Z", "lastFailedAt": null,
        "testing": false, "addedAt": "2026-12-30T10:00:00Z",
        "signedInAt": "2026-12-30T10:00:00Z", "bots": ["nightly"] });
    hub.answer(
        "AgentAccountList",
        data(json!({ "hubAgentAccounts": [account] })),
    );
    for token in [LOGIN_TOKEN, API_KEY] {
        let mut session = Desk::new().start(&hub, token, &[]).await.0;
        let names = session.tool_names().await;
        let own: Vec<_> = names
            .iter()
            .filter(|name| name.contains("account"))
            .collect();
        assert!(own.iter().any(|name| *name == "anima_code_accounts"));
        assert!(
            !own.iter().any(|name| name.contains("code_account_")),
            "no tool changes an account: {own:?}"
        );
        let answer = session
            .call("anima_code_accounts", json!({ "program": "codex" }))
            .await;
        let read = &structured(&answer)["accounts"][0];
        assert_eq!(
            (&read["label"], &read["state"], &read["bots"]),
            (&json!("Work"), &json!("WORKING"), &json!(["nightly"])),
            "{answer}"
        );
        assert!(!answer.to_string().contains(DEVICE), "{answer}");
        session.finish().await;
    }
}
