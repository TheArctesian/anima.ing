//! `anima code sessions list` and `show` (TH201, THR-286 to THR-289).

use serde_json::{Value, json};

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
        "importedAt": null, "listed": true,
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

#[tokio::test]
async fn th201_list_shows_references_and_passes_the_filters_and_the_cursor() {
    let hub = FakeHub::start().await;
    hub.answer("HubSessionReferences", references(true));
    let key = hub.operator(API_KEY);
    let run = key
        .run("code sessions list --program claude_code --project anima.ing --first 10 --after c0")
        .await;
    run.succeeds()
        .prints(&[SESSION, "Fix the login"])
        .says("--after c1");
    let asked = hub.sent("HubSessionReferences");
    assert_eq!(asked["program"], "claude_code");
    assert_eq!(asked["project"], "anima.ing");
    assert_eq!(asked["first"], 10);
    assert_eq!(asked["after"], "c0");
    let json = key.run("code sessions list --json").await.json();
    assert_eq!(json["nodes"][0]["id"], SESSION);
}

#[tokio::test]
async fn th201_show_reads_the_content_with_a_login_and_names_a_node_that_is_down() {
    let hub = FakeHub::start().await;
    hub.answer("HubSessionContent", content("READ", true));
    let show = format!("code sessions show {SESSION}");
    hub.operator(LOGIN)
        .run(&show)
        .await
        .succeeds()
        .prints(&["fix it"])
        .says("--after 7");
    let hub = FakeHub::start().await;
    hub.answer("HubSessionContent", content("NODE_DOWN", false));
    hub.operator(LOGIN)
        .run(&show)
        .await
        .succeeds()
        .says("which is down");
}

/// R-769: a node whose transcript sharing is off is up; it says that it does not share.
#[tokio::test]
async fn th202_show_says_not_shared_and_not_down_when_the_node_keeps_its_content() {
    let hub = FakeHub::start().await;
    hub.answer("HubSessionContent", content("NOT_SHARED", false));
    let login = hub.operator(LOGIN);
    let show = format!("code sessions show {SESSION}");
    let run = login.run(&show).await;
    run.succeeds().says(&format!("Not shared on {DEVICE}"));
    assert!(!run.stderr.contains("which is down"), "{run:?}");
    assert!(!run.stdout.contains("fix it"), "{run:?}");
    let json = login.run(&format!("{show} --json")).await.json();
    assert_eq!(json["state"], "NOT_SHARED");
    assert_eq!(json["entries"], json!([]));
}

#[tokio::test]
async fn th201_show_refuses_an_api_key_before_it_asks_the_hub() {
    let hub = FakeHub::start().await;
    hub.answer("HubSessionContent", content("READ", false));
    let run = hub
        .operator(API_KEY)
        .run(&format!("code sessions show {SESSION}"))
        .await;
    assert_ne!(run.code, 0, "{run:?}");
    run.says("person login");
    assert!(!hub.operations().contains(&"HubSessionContent".to_owned()));
}

#[tokio::test]
async fn th201_code_sessions_with_no_subcommand_still_lists_the_usage_sessions() {
    let hub = FakeHub::start().await;
    hub.operator(LOGIN)
        .run("code sessions --help")
        .await
        .succeeds()
        .prints(&["list", "--device"]);
}
