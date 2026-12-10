//! `anima agents threads --device` and `anima agents hub-thread` print the open question of a
//! thread on the hub (TH185, CMD-030).

use serde_json::{Value, json};

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data};

const TOKEN: &str = "login-token-for-hub-thread-tests";
const DEVICE: &str = "0190a000-0000-7000-8002-00000000000a";
const THREAD: &str = "0190a000-0000-7000-8009-0000000000f1";
const REQUEST: &str = "6d1c3f0e-8a42-4b6e-9a43-2d0f6c1b7e55";

fn summary() -> Value {
    json!({
        "id": THREAD, "deviceId": DEVICE, "onHub": false, "program": "claude_code", "state": "needs_you",
        "title": "Login fix", "startedAt": "2026-12-07T09:00:00Z",
        "activityAt": "2026-12-07T09:05:00Z", "repository": "anima.ing",
        "question": { "request": REQUEST, "text": "Push fix/812-login?\u{1b}[31m",
                      "choices": ["Push only", "Push and mark ready"] },
    })
}

#[tokio::test]
async fn th185_the_list_of_a_device_shows_the_open_question_and_its_choices() {
    let hub = FakeHub::start().await;
    hub.answer(
        "HubThreads",
        data(json!({ "agentThreads": {
            "nodes": [summary()], "pageInfo": { "hasNextPage": false, "endCursor": null } } })),
    );
    let run = Anima::new()
        .with("ANIMA_TOKEN", TOKEN)
        .with("ANIMA_HUB", &hub.origin)
        .run(&["agents", "threads", "--device", DEVICE])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(lines[0].contains("QUESTION"), "{}", run.stdout);
    assert!(
        lines[1].contains("Push fix/812-login?")
            && lines[1].contains("(Push only | Push and mark ready)"),
        "{}",
        run.stdout
    );
    assert!(
        !run.stdout.contains('\u{1b}'),
        "a control character reached the terminal"
    );

    let json = Anima::new()
        .with("ANIMA_TOKEN", TOKEN)
        .with("ANIMA_HUB", &hub.origin)
        .run(&["agents", "threads", "--device", DEVICE, "--json"])
        .await
        .json();
    assert_eq!(json["nodes"][0]["question"]["request"], REQUEST);

    let shared = Anima::new()
        .with("ANIMA_TOKEN", TOKEN)
        .with("ANIMA_HUB", &hub.origin)
        .run(&["agents", "threads", "--shared"])
        .await;
    assert_eq!(shared.code, 0, "{shared:?}");
    assert!(shared.stdout.contains("Push only"), "{}", shared.stdout);
    assert_eq!(
        json["nodes"][0]["question"]["choices"],
        json!(["Push only", "Push and mark ready"])
    );
}

#[tokio::test]
async fn th185_a_hub_thread_shows_its_open_question_before_its_entries() {
    let hub = FakeHub::start().await;
    hub.answer(
        "HubThread",
        data(json!({ "agentThread": {
            "summary": summary(),
            "entries": [{ "sequence": "1", "content": { "change": "prompt", "text": "fix it" } }],
            "lastSequence": "1" } })),
    );
    let run = Anima::new()
        .with("ANIMA_TOKEN", TOKEN)
        .with("ANIMA_HUB", &hub.origin)
        .run(&["agents", "hub-thread", THREAD])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(lines[1].starts_with("question"), "{}", run.stdout);
    assert!(
        lines[1].contains("(Push only | Push and mark ready)"),
        "{}",
        run.stdout
    );
    assert!(lines[2].starts_with('1'), "{}", run.stdout);
}
