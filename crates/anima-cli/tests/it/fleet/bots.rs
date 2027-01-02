//! THR-262, THR-268, THR-273, THR-281, CMD-030: `anima code bot` against the scripted hub.

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data};

const TOKEN: &str = "login-token-for-bot-tests";
const BOT: &str = "0190a000-0000-7000-b000-000000000001";
const PROJECT: &str = "0190a000-0000-7000-b000-000000000002";
const REPOSITORY: &str = "0190a000-0000-7000-b000-000000000003";

fn bot(state: &str, revision: i64) -> Value {
    json!({
        "id": BOT, "name": "nightly", "handle": "@anima-nightly", "program": "claude_code",
        "projectId": PROJECT, "repositoryId": REPOSITORY, "account": null,
        "place": { "anyDevice": false, "deviceId": null, "folder": null },
        "instructions": "Fix the failing tests.\nOpen a pull request.",
        "schedule": { "time": "03:00", "days": ["MONDAY", "FRIDAY"], "everyHours": null,
                      "timeZone": "Europe/Berlin" },
        "events": ["MENTION"], "askers": [{ "account": "42", "login": "octocat" }],
        "workers": 2, "workerCaution": 16, "state": state,
        "reason": if state == "WAITING" { json!("TERMS_NOT_CONFIRMED") } else { Value::Null },
        "reasonUntil": null, "nextAt": null, "activeRun": null, "activeWorkers": 0,
        "skippedWhilePaused": 0, "pauseCause": null, "pauseReason": null, "terms": null, "hubLoadWarning": false,
        "revision": revision, "createdAt": "2026-12-08T10:00:00Z",
        "changedAt": "2026-12-08T10:00:00Z",
    })
}

fn listed(hub: &FakeHub) {
    hub.answer("BotList", data(json!({ "bots": [bot("WAITING", 3)] })));
}

fn trigger(outcome: &str, thread: &Value) -> Value {
    json!({ "id": "t-1", "kind": "MENTION", "reference": "issue#3", "repositoryId": REPOSITORY,
            "author": "42", "authorLogin": "octocat", "at": "2026-12-08T11:00:00Z",
            "outcome": outcome, "reason": null, "thread": thread })
}

fn page(nodes: &[Value], more: bool) -> Value {
    data(json!({ "botTriggers": { "nodes": nodes,
        "pageInfo": { "hasNextPage": more, "endCursor": "next-1" } } }))
}

mod accounts;
mod any_device;
mod changes;
mod import;
mod run;
mod runner;
mod runs;
mod sign_ins;

#[tokio::test]
async fn thr_281_bot_list_and_show_print_the_bot_and_its_instructions() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer("BotGet", data(json!({ "bot": bot("WAITING", 3) })));
    let operator = hub.operator(TOKEN);
    operator
        .run("code bot list")
        .await
        .succeeds()
        .prints(&["nightly"]);
    operator
        .run("code bot show nightly")
        .await
        .succeeds()
        .prints(&["Fix the failing tests."]);
    assert_eq!(hub.sent("BotGet")["id"], BOT);
}

#[tokio::test]
async fn thr_281_bot_list_json_is_the_k1_value() {
    let hub = FakeHub::start().await;
    listed(&hub);
    let run = hub.operator(TOKEN).run("code bot list --json").await;
    assert_eq!(run.succeeds().json()[0]["handle"], "@anima-nightly");
}

#[tokio::test]
async fn thr_281_bot_triggers_filters_by_outcome() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer(
        "BotTriggers",
        page(&[trigger("REFUSED", &Value::Null)], false),
    );
    hub.operator(TOKEN)
        .run("code bot triggers nightly --outcome refused")
        .await
        .succeeds()
        .prints(&["octocat (42)"]);
    assert_eq!(hub.sent("BotTriggers")["outcome"], "REFUSED");
}

#[tokio::test]
async fn thr_268_bot_triggers_shows_the_account_of_a_refused_failed_run_and_the_runner_wait() {
    let hub = FakeHub::start().await;
    listed(&hub);
    let mut refused = trigger("REFUSED", &Value::Null);
    refused["kind"] = json!("FAILED_WORKFLOW_RUN");
    refused["reference"] = json!("run#77");
    refused["reason"] = json!("NOT_ON_LIST");
    refused["author"] = json!("9001");
    refused["authorLogin"] = json!("ci-\u{1b}[31mpusher");
    let mut waiting = trigger("WAITING", &Value::Null);
    waiting["reason"] = json!("RUNNER_NOT_READY");
    hub.answer("BotTriggers", page(&[refused, waiting], false));
    let run = hub.operator(TOKEN).run("code bot triggers nightly").await;
    run.succeeds().prints(&["(9001)", "RUNNER_NOT_READY"]);
    assert!(!run.stdout.contains('\u{1b}'), "{}", run.stdout);
}

#[tokio::test]
async fn thr_281_an_unknown_bot_is_not_found_with_exit_code_3() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.operator(TOKEN)
        .run("code bot show nobody --json")
        .await
        .exits(3);
}

#[tokio::test]
async fn thr_297_a_bot_that_the_hub_paused_says_why_and_missed_times_can_be_listed() {
    let hub = FakeHub::start().await;
    let mut paused = bot("PAUSED", 4);
    paused["pauseCause"] = json!("FAILURES");
    paused["pauseReason"] = json!("PROGRAM_FAILED");
    hub.answer("BotList", data(json!({ "bots": [paused.clone()] })));
    hub.answer("BotGet", data(json!({ "bot": paused })));
    hub.answer(
        "BotTriggers",
        page(&[trigger("MISSED", &Value::Null)], false),
    );
    let operator = hub.operator(TOKEN);
    operator
        .run("code bot list")
        .await
        .succeeds()
        .prints(&["PAUSED (by the hub after 5 failures)"]);
    operator
        .run("code bot show nightly")
        .await
        .succeeds()
        .prints(&["Last failure", "PROGRAM_FAILED"]);
    operator
        .run("code bot triggers nightly --outcome missed")
        .await
        .succeeds()
        .prints(&["MISSED"]);
    assert_eq!(hub.sent("BotTriggers")["outcome"], "MISSED");
}
