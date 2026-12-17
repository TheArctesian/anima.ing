//! Managed Code submissions through the real CLI and HTTP boundary.
use crate::kit::fake_hub::{FakeHub, data, refusal};
use serde_json::json;

const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";
const WORKSPACE: &str = "0190a000-0000-7000-8002-000000000002";
const REQUEST: &str = "0190a000-0000-7000-8002-000000000003";
const TOKEN: &str = "synthetic-managed-token";

#[tokio::test]
async fn managed_start_preserves_provider_prompt_and_request_identity() {
    for (provider, expected) in [("codex", "codex"), ("claude", "claude_code")] {
        let hub = FakeHub::start().await;
        hub.answer(
            "ManagedSubmit",
            data(json!({"queueManagedCodeCommand": REQUEST})),
        );
        let run = hub
            .operator(TOKEN)
            .run_with_input(
                &format!(
                    "code node start {DEVICE} {WORKSPACE} --generation 7 --request {REQUEST} \
                     --program {provider} --mode ask --prompt-file - --json"
                ),
                "inspect project\n",
            )
            .await;
        run.succeeds();
        assert_eq!(hub.operations(), ["ManagedSubmit"]);
        let sent = hub.sent("ManagedSubmit");
        let input = &sent["input"];
        assert_eq!(sent["device"], DEVICE);
        assert_eq!(input["workspace"], WORKSPACE);
        assert_eq!(input["request"], REQUEST);
        assert_eq!(input["generation"], "7");
        assert_eq!(input["action"]["program"], expected);
        assert_eq!(input["action"]["prompt"], "inspect project\n");
        assert_eq!(input["action"]["folder"], "/home/agent/workspace");
        assert_eq!(run.json()["executionConfirmed"], false);
    }
}

#[tokio::test]
async fn managed_unconfirmed_submission_retains_request_without_retrying() {
    let hub = FakeHub::start().await;
    hub.answer(
        "ManagedSubmit",
        refusal("INTERNAL", "Synthetic delivery failure"),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!(
            "code node stop {DEVICE} {WORKSPACE} {REQUEST} --generation 7 --request {REQUEST}"
        ))
        .await;
    assert_ne!(run.code, 0, "{run:?}");
    run.says(&format!("status {REQUEST}"))
        .says(&format!("--request {REQUEST}"));
    assert_eq!(hub.operations().len(), 1);
    assert_eq!(hub.sent("ManagedSubmit")["input"]["request"], REQUEST);
}

#[tokio::test]
async fn workspace_delete_requires_confirmation_and_preserves_zero_generation() {
    let hub = FakeHub::start().await;
    hub.answer(
        "WorkspaceSubmit",
        data(json!({"queueManagedWorkspaceRequest": REQUEST})),
    );
    let operator = hub.operator(TOKEN);
    let delete = format!(
        "code node workspace delete {DEVICE} {WORKSPACE} --generation 0 --request {REQUEST}"
    );
    let refused = operator.run(&delete).await;
    assert_ne!(refused.code, 0, "{refused:?}");
    refused.says("--confirm");
    assert_eq!(hub.operations(), Vec::<String>::new());
    operator
        .run(&format!("{delete} --confirm"))
        .await
        .succeeds();
    assert_eq!(hub.operations(), ["WorkspaceSubmit"]);
    assert_eq!(
        hub.sent("WorkspaceSubmit")["input"],
        json!({"request":REQUEST,"workspace":WORKSPACE,
        "action":{"kind":"delete","generation":0,"confirmed":true}})
    );
}
