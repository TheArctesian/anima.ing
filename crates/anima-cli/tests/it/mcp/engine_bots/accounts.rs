//! The tools `anima_code_accounts` and `anima_code_account_test` (THR-341, THR-347, THR-349, TH255, TH256,
//! MCP-004): a read that any session lists and a test, with no computer of a copy, and no tool that
//! changes an account.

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
            .filter(|name| name.contains("code_account"))
            .collect();
        assert!(own.iter().any(|name| *name == "anima_code_accounts"));
        assert!(
            own.iter()
                .all(|name| ["anima_code_accounts", "anima_code_account_test"]
                    .contains(&name.as_str())),
            "no tool renames, removes or signs in an account: {own:?}"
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

#[tokio::test]
async fn thr_347_code_account_test_starts_one_test_by_the_label() {
    let hub = hub().await;
    let account = json!({ "id": "a-1", "program": "codex", "label": "Work",
        "kind": "COMPUTER_COPY", "deviceId": DEVICE, "isDefault": true, "state": "NOT_USED",
        "failure": null, "lastWorkedAt": null, "lastFailedAt": null, "testing": true,
        "addedAt": "2026-12-30T10:00:00Z", "signedInAt": "2026-12-30T10:00:00Z", "bots": [] });
    hub.answer(
        "AgentAccountList",
        data(json!({ "hubAgentAccounts": [account] })),
    );
    hub.answer(
        "AgentAccountTest",
        data(json!({ "testHubAgentAccount": account })),
    );
    let mut session = Desk::new()
        .start(&hub, LOGIN_TOKEN, &["--allow-write"])
        .await
        .0;
    let answer = session
        .call("anima_code_account_test", json!({ "account": "Work" }))
        .await;
    assert_eq!(structured(&answer)["account"]["testing"], true, "{answer}");
    assert!(!answer.to_string().contains(DEVICE), "{answer}");
    assert_eq!(hub.sent("AgentAccountTest"), json!({ "id": "a-1" }));
    session.finish().await;
}
