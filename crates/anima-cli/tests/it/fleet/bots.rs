//! THR-262, THR-268, THR-273, THR-281, CMD-030: `anima code bot` against the scripted hub.

use serde_json::{Value, json};

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data, refusal};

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
        "place": { "deviceId": null, "folder": null },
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
}

#[tokio::test]
async fn thr_281_bot_make_sends_the_definition_and_says_the_terms_wait() {
    let hub = FakeHub::start().await;
    hub.answer("BotMake", data(json!({ "makeBot": bot("WAITING", 1) })));
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "make",
            "--name",
            "nightly",
            "--program",
            "claude-code",
            "--project",
            PROJECT,
            "--repository",
            REPOSITORY,
            "--instructions",
            "Fix tests.",
            "--at",
            "03:00",
            "--days",
            "mon,fri",
            "--time-zone",
            "Europe/Berlin",
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    let input = &sent(&hub, "BotMake")["input"];
    assert_eq!(input["schedule"]["days"], json!(["MONDAY", "FRIDAY"]));
    assert_eq!(input["workers"], 0);
    assert_eq!(input["program"], "claude_code");
}

#[tokio::test]
async fn thr_281_bot_make_without_a_project_is_a_usage_error_before_the_hub() {
    let hub = FakeHub::start().await;
    let run = signed_in()
        .run(&["code", "bot", "make", "--name", "x", "--hub", &hub.origin])
        .await;
    assert_eq!(run.code, 2, "{run:?}");
    assert!(hub.seen().is_empty());
}

#[tokio::test]
async fn thr_273_bot_change_lays_the_flags_over_the_bot_with_its_revision() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer("BotGet", data(json!({ "bot": bot("WAITING", 3) })));
    hub.answer("BotChange", data(json!({ "changeBot": bot("WAITING", 4) })));
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "change",
            "nightly",
            "--workers",
            "5",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    let asked = sent(&hub, "BotChange");
    assert_eq!(asked["revision"], 3);
    assert_eq!(asked["input"]["workers"], 5);
    assert_eq!(asked["input"]["name"], "nightly");
    assert_eq!(
        asked["input"]["instructions"],
        "Fix the failing tests.\nOpen a pull request."
    );
}

#[tokio::test]
async fn thr_281_bot_change_with_no_flag_is_a_usage_error() {
    let hub = FakeHub::start().await;
    let run = signed_in()
        .run(&["code", "bot", "change", "nightly", "--hub", &hub.origin])
        .await;
    assert_eq!(run.code, 2, "{run:?}");
    assert!(hub.seen().is_empty());
}

#[tokio::test]
async fn thr_279_bot_pause_and_resume_call_their_mutations() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer("BotPause", data(json!({ "pauseBot": bot("PAUSED", 3) })));
    hub.answer("BotResume", data(json!({ "resumeBot": bot("ACTIVE", 3) })));
    for verb in ["pause", "resume"] {
        let run = signed_in()
            .run(&["code", "bot", verb, "nightly", "--hub", &hub.origin])
            .await;
        assert_eq!(run.code, 0, "{verb}: {run:?}");
    }
    assert_eq!(sent(&hub, "BotPause")["id"], BOT);
    assert_eq!(sent(&hub, "BotResume")["id"], BOT);
}

#[tokio::test]
async fn thr_281_bot_stop_needs_yes_when_it_cannot_ask() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer("BotStop", data(json!({ "stopBot": bot("ACTIVE", 3) })));
    let refused = signed_in()
        .run(&["code", "bot", "stop", "nightly", "--hub", &hub.origin])
        .await;
    assert_ne!(refused.code, 0, "{refused:?}");
    assert_eq!(sent(&hub, "BotStop"), Value::Null);
    let stopped = signed_in()
        .run(&[
            "code",
            "bot",
            "stop",
            "nightly",
            "--yes",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(stopped.code, 0, "{stopped:?}");
    assert_eq!(sent(&hub, "BotStop")["id"], BOT);
}

#[tokio::test]
async fn mcp_007_bot_delete_sends_the_typed_name_and_shows_the_hub_refusal() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer(
        "BotDelete",
        refusal("VALIDATION", "The name does not match."),
    );
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "delete",
            "nightly",
            "--confirm",
            "other",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_ne!(run.code, 0, "{run:?}");
    assert_eq!(sent(&hub, "BotDelete")["confirm"], "other");
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer("BotDelete", data(json!({ "deleteBot": BOT })));
    let done = signed_in()
        .run(&[
            "code",
            "bot",
            "delete",
            "nightly",
            "--confirm",
            "nightly",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(done.code, 0, "{done:?}");
    assert!(done.stdout.contains(BOT), "{}", done.stdout);
}

#[tokio::test]
async fn thr_268_bot_askers_replaces_the_list_and_the_hub_refusal_for_a_key_is_shown() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer(
        "BotAskers",
        refusal("FORBIDDEN", "Only a login may change who may ask."),
    );
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "askers",
            "nightly",
            "42",
            "43",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_ne!(run.code, 0, "{run:?}");
    let asked = sent(&hub, "BotAskers");
    assert_eq!(
        (&asked["revision"], &asked["accounts"]),
        (&json!(3), &json!(["42", "43"]))
    );
    let bare = signed_in()
        .run(&["code", "bot", "askers", "nightly", "--hub", &hub.origin])
        .await;
    assert_eq!(bare.code, 2, "{bare:?}");
}

#[tokio::test]
async fn thr_273_bot_confirm_sends_the_revision_that_it_showed() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer("BotGet", data(json!({ "bot": bot("WAITING", 3) })));
    hub.answer(
        "BotConfirm",
        data(json!({ "confirmBotTerms": bot("ACTIVE", 3) })),
    );
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "confirm",
            "nightly",
            "--yes",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    let asked = sent(&hub, "BotConfirm");
    assert_eq!(
        (&asked["revision"], &asked["hubLoad"]),
        (&json!(3), &json!(false))
    );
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

#[tokio::test]
async fn thr_264_bot_change_on_hub_moves_the_bot_to_the_hub_and_keeps_the_global_hub_flag() {
    let hub = FakeHub::start().await;
    listed(&hub);
    let mut node = bot("WAITING", 3);
    node["place"] = json!({ "deviceId": "device-1", "folder": "/srv/anima" });
    hub.answer("BotGet", data(json!({ "bot": node })));
    hub.answer("BotChange", data(json!({ "changeBot": bot("WAITING", 4) })));
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "change",
            "nightly",
            "--on-hub",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(sent(&hub, "BotChange")["input"]["place"], Value::Null);
}
