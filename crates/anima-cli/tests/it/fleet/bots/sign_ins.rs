//! TH207, K8 Section 14, R-770, R-771, CMD-030: `anima code bot copy-sign-in` and
//! `sign-in-sources` against the scripted hub.

use serde_json::{Value, json};

use super::TOKEN;
use crate::kit::fake_hub::{FakeHub, data, refusal};

const NODE: &str = "0190a000-0000-7000-b000-0000000000aa";

fn copied() -> Value {
    json!({ "copyAgentSignInToHub": {
        "program": "claude_code", "deviceId": NODE, "copiedAt": "2026-12-09T10:00:00Z" } })
}

fn source(copy: &str, state: &str) -> Value {
    json!({ "deviceId": NODE, "program": "codex", "state": state, "copy": copy,
            "reportedAt": "2026-12-09T09:00:00Z" })
}

#[tokio::test]
async fn th207_copy_sign_in_asks_first_and_sends_the_program_and_the_node() {
    let hub = FakeHub::start().await;
    hub.answer("AgentSignInCopy", data(copied()));
    let operator = hub.operator(TOKEN);
    let copy = format!("code bot copy-sign-in --program claude-code --from {NODE}");
    let asked = operator.run(&copy).await;
    assert_ne!(asked.code, 0, "{asked:?}");
    asked.says("--yes");
    assert_eq!(hub.sent("AgentSignInCopy"), Value::Null);
    operator
        .run(&format!("{copy} --yes"))
        .await
        .succeeds()
        .prints(&["claude_code", NODE, "2026-12-09T10:00:00Z"]);
    assert_eq!(
        hub.sent("AgentSignInCopy"),
        json!({ "program": "claude_code", "device": NODE })
    );
}

#[tokio::test]
async fn th207_copy_sign_in_json_is_the_k1_value_with_no_secret() {
    let hub = FakeHub::start().await;
    hub.answer("AgentSignInCopy", data(copied()));
    let run = hub
        .operator(TOKEN)
        .run(&format!(
            "code bot copy-sign-in --program claude-code --from {NODE} --yes --json"
        ))
        .await;
    assert_eq!(run.succeeds().json(), copied()["copyAgentSignInToHub"]);
}

#[tokio::test]
async fn th207_copy_sign_in_shows_the_sentence_of_the_hub_when_the_node_refuses() {
    let hub = FakeHub::start().await;
    let sentence = "studio does not permit a copy of codex. At that computer, run \
                    `anima-daemon sign-ins allow codex`.";
    hub.answer("AgentSignInCopy", refusal("VALIDATION", sentence));
    let run = hub
        .operator(TOKEN)
        .run(&format!(
            "code bot copy-sign-in --program codex --from {NODE} --yes"
        ))
        .await;
    assert_ne!(run.code, 0, "{run:?}");
    run.says("anima-daemon sign-ins allow codex");
}

#[tokio::test]
async fn th207_sign_in_sources_says_what_to_do_next_for_each_node() {
    let hub = FakeHub::start().await;
    hub.answer(
        "AgentSignInSourcesRead",
        data(json!({ "agentSignInSources": [source("OFF", "SIGNED_IN")] })),
    );
    hub.operator(TOKEN)
        .run("code bot sign-in-sources --program codex")
        .await
        .succeeds()
        .prints(&[
            NODE,
            "SIGNED_IN",
            "OFF",
            "anima-daemon sign-ins allow codex",
        ]);
    assert_eq!(
        hub.sent("AgentSignInSourcesRead"),
        json!({ "program": "codex" })
    );
}

#[tokio::test]
async fn it_3_sign_in_prints_the_page_and_sends_nothing() {
    let hub = FakeHub::start().await;
    let run = hub.operator(TOKEN).run("code bot sign-in codex").await;
    run.succeeds()
        .prints(&["codex", "/settings#settings-integrations"]);
    assert!(hub.seen().is_empty(), "the command starts nothing");
}

#[tokio::test]
async fn th207_sign_in_sources_json_is_the_k1_list() {
    let hub = FakeHub::start().await;
    let sources = json!([
        source("PERMITTED", "SIGNED_IN"),
        source("UNSUPPORTED", "UNKNOWN")
    ]);
    hub.answer(
        "AgentSignInSourcesRead",
        data(json!({ "agentSignInSources": sources })),
    );
    let run = hub
        .operator(TOKEN)
        .run("code bot sign-in-sources --json")
        .await;
    assert_eq!(run.succeeds().json(), sources);
    assert_eq!(
        hub.sent("AgentSignInSourcesRead"),
        json!({ "program": null })
    );
}
