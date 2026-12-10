//! TH215, K12 Section 12, CMD-030: `anima code runner` against the scripted hub.

use serde_json::{Value, json};

use super::signed_in;
use crate::kit::fake_hub::{FakeHub, data};

fn runner(state: &str) -> Value {
    json!({
        "state": state, "version": "0.9.3", "slots": 2, "activeRuns": 1,
        "programs": [
            { "program": "claude_code", "version": "2.3.1", "installed": false },
            { "program": "codex", "version": "0.71.0", "installed": true },
        ],
        "memoryMib": 4096, "processors": 2.0, "seenAt": "2026-12-08T10:00:00Z",
        "egress": if state == "EGRESS_OPEN" { "OPEN" } else { "RESTRICTED" },
    })
}

#[tokio::test]
async fn th215_code_runner_shows_the_state_the_slots_and_the_programs() {
    let hub = FakeHub::start().await;
    hub.answer(
        "HubRunnerRead",
        data(json!({ "hubRunner": runner("READY") })),
    );
    let run = signed_in()
        .run(&["code", "runner", "--hub", &hub.origin])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    for shown in [
        "READY",
        "0.9.3",
        "2 (1 active)",
        "0.71.0 (installed)",
        "2.3.1 (on demand)",
    ] {
        assert!(run.stdout.contains(shown), "{shown}: {}", run.stdout);
    }
}

#[tokio::test]
async fn th215_code_runner_says_why_a_runner_with_an_open_route_takes_no_run() {
    let hub = FakeHub::start().await;
    hub.answer(
        "HubRunnerRead",
        data(json!({ "hubRunner": runner("EGRESS_OPEN") })),
    );
    let run = signed_in()
        .run(&["code", "runner", "--hub", &hub.origin])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(
        run.stdout
            .contains("The runner waits for the firewall step."),
        "{}",
        run.stdout
    );
}

#[tokio::test]
async fn th215_code_runner_json_is_the_k1_value() {
    let hub = FakeHub::start().await;
    hub.answer(
        "HubRunnerRead",
        data(json!({ "hubRunner": runner("TOO_SMALL") })),
    );
    let run = signed_in()
        .run(&["code", "runner", "--json", "--hub", &hub.origin])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.json(), runner("TOO_SMALL"));
}
