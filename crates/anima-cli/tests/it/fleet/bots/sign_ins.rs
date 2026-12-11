//! TH207, K8 Section 14, R-770, R-771, CMD-030: `anima code bot copy-sign-in` and
//! `sign-in-sources` against the scripted hub.

use serde_json::{Value, json};

use super::{sent, signed_in};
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
    let asked = signed_in()
        .run(&[
            "code",
            "bot",
            "copy-sign-in",
            "--program",
            "claude-code",
            "--from",
            NODE,
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_ne!(asked.code, 0, "{asked:?}");
    assert!(asked.stderr.contains("--yes"), "{}", asked.stderr);
    assert_eq!(sent(&hub, "AgentSignInCopy"), Value::Null);

    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "copy-sign-in",
            "--program",
            "claude-code",
            "--from",
            NODE,
            "--yes",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(
        sent(&hub, "AgentSignInCopy"),
        json!({ "program": "claude_code", "device": NODE })
    );
    for shown in ["claude_code", NODE, "2026-12-09T10:00:00Z"] {
        assert!(run.stdout.contains(shown), "{shown}: {}", run.stdout);
    }
}

#[tokio::test]
async fn th207_copy_sign_in_json_is_the_k1_value_with_no_secret() {
    let hub = FakeHub::start().await;
    hub.answer("AgentSignInCopy", data(copied()));
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "copy-sign-in",
            "--program",
            "claude-code",
            "--from",
            NODE,
            "--yes",
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.json(), copied()["copyAgentSignInToHub"]);
}

#[tokio::test]
async fn th207_copy_sign_in_shows_the_sentence_of_the_hub_when_the_node_refuses() {
    let hub = FakeHub::start().await;
    let sentence = "studio does not permit a copy of codex. At that computer, run \
                    `anima-daemon sign-ins allow codex`.";
    hub.answer("AgentSignInCopy", refusal("VALIDATION", sentence));
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "copy-sign-in",
            "--program",
            "codex",
            "--from",
            NODE,
            "--yes",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_ne!(run.code, 0, "{run:?}");
    assert!(
        run.stderr.contains("anima-daemon sign-ins allow codex"),
        "{}",
        run.stderr
    );
}

#[tokio::test]
async fn th207_sign_in_sources_says_what_to_do_next_for_each_node() {
    let hub = FakeHub::start().await;
    hub.answer(
        "AgentSignInSourcesRead",
        data(json!({ "agentSignInSources": [source("OFF", "SIGNED_IN")] })),
    );
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "sign-in-sources",
            "--program",
            "codex",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(
        sent(&hub, "AgentSignInSourcesRead"),
        json!({ "program": "codex" })
    );
    for shown in [
        NODE,
        "SIGNED_IN",
        "OFF",
        "anima-daemon sign-ins allow codex",
    ] {
        assert!(run.stdout.contains(shown), "{shown}: {}", run.stdout);
    }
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
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "sign-in-sources",
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.json(), sources);
    assert_eq!(
        sent(&hub, "AgentSignInSourcesRead"),
        json!({ "program": null })
    );
}
