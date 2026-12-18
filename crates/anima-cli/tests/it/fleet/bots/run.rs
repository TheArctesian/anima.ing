//! `anima code bot run`: one run by hand through `runBot` (THR-264, THR-281; TH193).

use serde_json::json;

use super::{BOT, TOKEN, listed, trigger};
use crate::kit::fake_hub::{FakeHub, data};

const REQUEST: &str = "0190a000-0000-7000-b000-0000000000aa";

#[tokio::test]
async fn th193_bot_run_sends_one_request_and_shows_a_wait_as_its_answer() {
    let hub = FakeHub::start().await;
    listed(&hub);
    let mut waiting = trigger("WAITING", &json!(null));
    waiting["kind"] = json!("MANUAL");
    waiting["reason"] = json!("RUNNER_NOT_READY");
    hub.answer("BotRun", data(json!({ "runBot": waiting })));
    hub.operator(TOKEN)
        .run("code bot run nightly")
        .await
        .succeeds()
        .prints(&["RUNNER_NOT_READY"]);
    let input = &hub.sent("BotRun")["input"];
    assert_eq!(input["bot"], BOT);
    let request = input["request"].as_str().unwrap_or_default();
    assert!(uuid::Uuid::parse_str(request).is_ok(), "{input}");
}

#[tokio::test]
async fn th193_bot_run_retries_with_the_request_that_it_is_given() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer(
        "BotRun",
        data(json!({ "runBot": trigger("STARTED", &json!("thread-1")) })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("code bot run nightly --request {REQUEST} --json"))
        .await;
    assert_eq!(run.succeeds().json()["outcome"], "STARTED");
    assert_eq!(hub.sent("BotRun")["input"]["request"], REQUEST);
}
