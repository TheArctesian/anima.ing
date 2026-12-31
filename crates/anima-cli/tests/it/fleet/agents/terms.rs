//! `anima code terms` (BOT-038, THR-233 to THR-235, R-737).

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data, refusal};

const LOGIN: &str = "login-token-for-agent-terms-tests";
const DEVICE: &str = "0190a000-0000-7000-8002-00000000000a";
const REVISION: &str = "2026-11-29/restricted/documented";

fn row(confirmed_at: Option<&str>) -> Value {
    json!({ "program": "codex", "vendor": "OpenAI", "verdict": "restricted",
        "checkedOn": "2026-11-29", "url": "https://openai.com/policies/row-terms-of-use/",
        "revision": REVISION, "confirmedAt": confirmed_at })
}

async fn hub() -> FakeHub {
    let hub = FakeHub::start().await;
    hub.answer("AgentTermsList", data(json!({ "agentTerms": [row(None)] })));
    hub
}

#[tokio::test]
async fn thr_233_confirm_sends_the_revision_that_was_read_only_after_a_yes() {
    let hub = hub().await;
    let confirm = format!("code terms confirm codex --on {DEVICE}");
    let operator = hub.operator(LOGIN);
    operator.run(&confirm).await.exits(2);
    assert_eq!(
        hub.operations(),
        ["AgentTermsList"],
        "no answer without a yes"
    );

    hub.answer(
        "AgentTermsAnswered",
        data(json!({ "answerAgentTerms": row(Some("2026-12-27T09:00:00Z")) })),
    );
    operator
        .run(&format!("{confirm} --yes"))
        .await
        .succeeds()
        .prints(&["2026-12-27T09:00:00Z"]);
    assert_eq!(
        hub.sent("AgentTermsAnswered")["input"],
        json!({ "device": DEVICE, "program": "codex", "revision": REVISION, "answer": "confirm" })
    );
}

#[tokio::test]
async fn thr_233_list_shows_what_waits_and_a_refusal_is_said() {
    let hub = hub().await;
    let operator = hub.operator(LOGIN);
    operator.run("code terms list").await.succeeds().prints(&[
        "codex",
        "OpenAI",
        "restricted",
        "2026-11-29",
        "no",
    ]);
    hub.answer(
        "AgentTermsAnswered",
        refusal(
            "FORBIDDEN",
            "Only a person can answer for the terms of an agent.",
        ),
    );
    operator
        .run("code terms withdraw codex")
        .await
        .says("Only a person");
}
