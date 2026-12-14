//! THR-262, THR-268, THR-273, THR-281, CMD-030: `anima code bot` against the scripted hub.

use serde_json::{Value, json};

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data};

const BOT: &str = "0190a000-0000-7000-b000-000000000001";
const PROJECT: &str = "0190a000-0000-7000-b000-000000000002";
const REPOSITORY: &str = "0190a000-0000-7000-b000-000000000003";

fn signed_in() -> Anima {
    Anima::new().with("ANIMA_TOKEN", "login-token-for-bot-tests")
}

fn bot(state: &str, revision: i64) -> Value {
    json!({
        "id": BOT, "name": "nightly", "handle": "@anima-nightly", "program": "claude_code",
        "projectId": PROJECT, "repositoryId": REPOSITORY,
        "place": { "anyDevice": false, "deviceId": null, "folder": null },
        "instructions": "Fix the failing tests.\nOpen a pull request.",
        "schedule": { "time": "03:00", "days": ["MONDAY", "FRIDAY"], "everyHours": null,
                      "timeZone": "Europe/Berlin" },
        "events": ["MENTION"], "askers": [{ "account": "42", "login": "octocat" }],
        "workers": 2, "workerCaution": 16, "state": state,
        "reason": if state == "WAITING" { json!("TERMS_NOT_CONFIRMED") } else { Value::Null },
        "reasonUntil": null, "nextAt": null, "activeRun": null, "activeWorkers": 0,
        "skippedWhilePaused": 0, "terms": null, "hubLoadWarning": false,
        "revision": revision, "createdAt": "2026-12-08T10:00:00Z",
        "changedAt": "2026-12-08T10:00:00Z",
    })
}

fn listed(hub: &FakeHub) {
    hub.answer("BotList", data(json!({ "bots": [bot("WAITING", 3)] })));
}

fn sent(hub: &FakeHub, operation: &str) -> Value {
    hub.seen()
        .into_iter()
        .find(|seen| seen.operation == operation)
        .map_or(Value::Null, |seen| seen.variables)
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

mod any_device;
mod changes;
mod import;
mod run;
mod runner;
mod sign_ins;

#[tokio::test]
async fn thr_281_bot_list_and_show_print_the_bot_and_its_instructions() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer("BotGet", data(json!({ "bot": bot("WAITING", 3) })));
    let list = signed_in()
        .run(&["code", "bot", "list", "--hub", &hub.origin])
        .await;
    assert_eq!(list.code, 0, "{list:?}");
    assert!(list.stdout.contains("nightly"), "{}", list.stdout);
    let show = signed_in()
        .run(&["code", "bot", "show", "nightly", "--hub", &hub.origin])
        .await;
    assert_eq!(show.code, 0, "{show:?}");
    assert!(
        show.stdout.contains("Fix the failing tests."),
        "{}",
        show.stdout
    );
    assert_eq!(sent(&hub, "BotGet")["id"], BOT);
}

#[tokio::test]
async fn thr_281_bot_list_json_is_the_k1_value() {
    let hub = FakeHub::start().await;
    listed(&hub);
    let run = signed_in()
        .run(&["code", "bot", "list", "--json", "--hub", &hub.origin])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.json()[0]["handle"], "@anima-nightly");
}

#[tokio::test]
async fn thr_281_bot_runs_lists_only_the_triggers_that_started_a_run_with_their_threads() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer(
        "BotTriggers",
        page(&[trigger("STARTED", &json!("thread-9"))], true),
    );
    let run = signed_in()
        .run(&["code", "bot", "runs", "nightly", "--hub", &hub.origin])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stdout.contains("thread-9"), "{}", run.stdout);
    let asked = sent(&hub, "BotTriggers");
    assert_eq!(
        (&asked["outcome"], &asked["bot"]),
        (&json!("STARTED"), &json!(BOT))
    );
    assert!(run.stderr.contains("--after next-1"), "{}", run.stderr);
}

#[tokio::test]
async fn thr_281_bot_triggers_filters_by_outcome() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer(
        "BotTriggers",
        page(&[trigger("REFUSED", &Value::Null)], false),
    );
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "triggers",
            "nightly",
            "--outcome",
            "refused",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(sent(&hub, "BotTriggers")["outcome"], "REFUSED");
    assert!(run.stdout.contains("octocat (42)"), "{}", run.stdout);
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
    let run = signed_in()
        .run(&["code", "bot", "triggers", "nightly", "--hub", &hub.origin])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stdout.contains("(9001)"), "{}", run.stdout);
    assert!(run.stdout.contains("RUNNER_NOT_READY"), "{}", run.stdout);
    assert!(!run.stdout.contains('\u{1b}'), "{}", run.stdout);
}

#[tokio::test]
async fn thr_281_an_unknown_bot_is_not_found_with_exit_code_3() {
    let hub = FakeHub::start().await;
    listed(&hub);
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "show",
            "nobody",
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 3, "{run:?}");
}
