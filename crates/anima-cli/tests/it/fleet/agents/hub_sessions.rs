//! `anima code sessions list`, `show` and `import` (TH201, THR-286 to THR-289).

use serde_json::{Value, json};

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data};

const LOGIN: &str = "login-token-for-hub-session-tests";
const API_KEY: &str = "anima_apikeyforhubsessiontests0123456789";
const DEVICE: &str = "0190a000-0000-7000-8002-00000000000a";
const SESSION: &str = "0190a000-0000-7000-800a-0000000000a1";

fn reference() -> Value {
    json!({
        "id": SESSION, "deviceId": DEVICE, "program": "claude_code", "sessionId": "abc",
        "repository": "anima.ing", "title": "Fix the login",
        "startedAt": "2026-12-07T09:00:00Z", "activityAt": "2026-12-07T09:05:00Z",
    })
}

fn references(more: bool) -> Value {
    data(json!({ "agentSessionReferences": {
        "nodes": [reference()],
        "pageInfo": { "hasNextPage": more, "endCursor": if more { json!("c1") } else { Value::Null } } } }))
}

fn content(state: &str, more: bool) -> Value {
    data(json!({ "agentSessionContent": {
        "reference": reference(), "state": state, "more": more,
        "entries": if state == "READ" {
            json!([{ "sequence": "7", "content": { "text": "fix it" } }])
        } else { json!([]) } } }))
}

fn anima(hub: &FakeHub, token: &str) -> Anima {
    Anima::new()
        .with("ANIMA_TOKEN", token)
        .with("ANIMA_HUB", &hub.origin)
}

#[tokio::test]
async fn th201_list_shows_references_and_passes_the_filters_and_the_cursor() {
    let hub = FakeHub::start().await;
    hub.answer("HubSessionReferences", references(true));
    let run = anima(&hub, API_KEY)
        .run(&[
            "code",
            "sessions",
            "list",
            "--program",
            "claude_code",
            "--project",
            "anima.ing",
            "--first",
            "10",
            "--after",
            "c0",
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(
        run.stdout.contains(SESSION) && run.stdout.contains("Fix the login"),
        "{}",
        run.stdout
    );
    assert!(run.stderr.contains("--after c1"), "{}", run.stderr);
    let asked = hub
        .seen()
        .into_iter()
        .find(|request| request.operation == "HubSessionReferences")
        .expect("a request");
    assert_eq!(asked.variables["program"], "claude_code");
    assert_eq!(asked.variables["project"], "anima.ing");
    assert_eq!(asked.variables["first"], 10);
    assert_eq!(asked.variables["after"], "c0");

    let json = anima(&hub, API_KEY)
        .run(&["code", "sessions", "list", "--json"])
        .await
        .json();
    assert_eq!(json["nodes"][0]["id"], SESSION);
}

#[tokio::test]
async fn th201_show_reads_the_content_with_a_login_and_names_a_node_that_is_down() {
    let hub = FakeHub::start().await;
    hub.answer("HubSessionContent", content("READ", true));
    let run = anima(&hub, LOGIN)
        .run(&["code", "sessions", "show", SESSION])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stdout.contains("fix it"), "{}", run.stdout);
    assert!(run.stderr.contains("--after 7"), "{}", run.stderr);

    let hub = FakeHub::start().await;
    hub.answer("HubSessionContent", content("NODE_DOWN", false));
    let down = anima(&hub, LOGIN)
        .run(&["code", "sessions", "show", SESSION])
        .await;
    assert_eq!(down.code, 0, "{down:?}");
    assert!(down.stderr.contains("which is down"), "{}", down.stderr);
}

/// R-NEW-codev6g: a node whose transcript sharing is off is up; it says that it does not share.
#[tokio::test]
async fn th202_show_says_not_shared_and_not_down_when_the_node_keeps_its_content() {
    let hub = FakeHub::start().await;
    hub.answer("HubSessionContent", content("NOT_SHARED", false));
    let run = anima(&hub, LOGIN)
        .run(&["code", "sessions", "show", SESSION])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(
        run.stderr.contains(&format!("Not shared on {DEVICE}")),
        "{}",
        run.stderr
    );
    assert!(!run.stderr.contains("which is down"), "{}", run.stderr);
    assert!(!run.stdout.contains("fix it"), "{}", run.stdout);

    let json = anima(&hub, LOGIN)
        .run(&["code", "sessions", "show", SESSION, "--json"])
        .await
        .json();
    assert_eq!(json["state"], "NOT_SHARED");
    assert_eq!(json["entries"], json!([]));
}

#[tokio::test]
async fn th201_show_refuses_an_api_key_before_it_asks_the_hub() {
    let hub = FakeHub::start().await;
    hub.answer("HubSessionContent", content("READ", false));
    let run = anima(&hub, API_KEY)
        .run(&["code", "sessions", "show", SESSION])
        .await;
    assert_ne!(run.code, 0);
    assert!(run.stderr.contains("person login"), "{}", run.stderr);
    assert!(
        hub.seen()
            .iter()
            .all(|request| request.operation != "HubSessionContent")
    );
}

#[tokio::test]
async fn th201_import_prints_the_reference_and_asks_for_no_content() {
    let hub = FakeHub::start().await;
    hub.answer("HubSessionReferences", references(false));
    let run = anima(&hub, API_KEY)
        .run(&["code", "sessions", "import", SESSION])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stdout.contains("Fix the login"), "{}", run.stdout);
    assert!(
        hub.seen()
            .iter()
            .all(|request| request.operation != "HubSessionContent")
    );

    let missing = anima(&hub, API_KEY)
        .run(&[
            "code",
            "sessions",
            "import",
            "0190a000-0000-7000-800a-0000000000ff",
        ])
        .await;
    assert_eq!(missing.code, 3, "{missing:?}");
}

#[tokio::test]
async fn th201_code_sessions_with_no_subcommand_still_lists_the_usage_sessions() {
    let hub = FakeHub::start().await;
    let run = anima(&hub, LOGIN)
        .run(&["code", "sessions", "--help"])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(
        run.stdout.contains("list") && run.stdout.contains("--device"),
        "{}",
        run.stdout
    );
}
