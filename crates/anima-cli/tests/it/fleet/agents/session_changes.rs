//! `anima code sessions import`, `forget` and `start` (TH211, Section 6.16.1, R-770).

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data, refusal};

const LOGIN: &str = "login-token-for-session-change-tests";
const API_KEY: &str = "anima_apikeyforsessionchangetests0123456";
const DEVICE: &str = "0190a000-0000-7000-8002-00000000000a";
const SESSION: &str = "0190a000-0000-7000-800a-0000000000a1";
const LAUNCH: &str = "0190a000-0000-7000-800b-0000000000b1";

fn receipt() -> Value {
    data(json!({ "startAgentSession": {
        "launch": LAUNCH, "state": "queued", "cause": null, "thread": null,
        "binding": "waiting", "firstCommand": "0190a000-0000-7000-800c-0000000000c1" } }))
}

fn start_input(hub: &FakeHub) -> Value {
    hub.sent("HubSessionStart")["input"].clone()
}

const PLACE: &str = "--program codex --project github.com/acme/app";

#[tokio::test]
async fn th211_import_marks_the_reference_and_an_unknown_one_is_not_found() {
    let hub = FakeHub::start().await;
    hub.answer(
        "HubSessionImport",
        data(json!({ "importAgentSession": {
            "id": SESSION, "deviceId": DEVICE, "program": "claude_code", "sessionId": "abc",
            "repository": "github.com/acme/app", "title": "Fix the login",
            "importedAt": "2026-12-08T09:00:00Z", "listed": true } })),
    );
    let import = format!("code sessions import {SESSION}");
    hub.operator(API_KEY)
        .run(&import)
        .await
        .succeeds()
        .prints(&["2026-12-08T09:00:00Z"]);
    assert!(!hub.operations().contains(&"HubSessionContent".to_owned()));

    let hub = FakeHub::start().await;
    hub.answer(
        "HubSessionImport",
        refusal("NOT_FOUND", "No session reference has this ID."),
    );
    hub.operator(API_KEY).run(&import).await.exits(3);
}

#[tokio::test]
async fn th211_forget_says_whether_the_session_was_in_the_inbox() {
    let hub = FakeHub::start().await;
    hub.answer(
        "HubSessionForget",
        data(json!({ "removeAgentSessionImport": false })),
    );
    let operator = hub.operator(API_KEY);
    operator
        .run(&format!("code sessions forget {SESSION}"))
        .await
        .succeeds()
        .says("was not in the inbox");
    hub.answer(
        "HubSessionReferences",
        data(json!({ "agentSessionReferences": {
            "nodes": [], "pageInfo": { "hasNextPage": false, "endCursor": null } } })),
    );
    operator
        .run("code sessions list --imported")
        .await
        .succeeds();
    assert_eq!(hub.sent("HubSessionReferences")["imported"], true);
}

#[tokio::test]
async fn th211_start_reads_the_prompt_from_standard_input_and_keeps_the_launch() {
    let hub = FakeHub::start().await;
    hub.answer("HubSessionStart", receipt());
    hub.operator(API_KEY)
        .run_with_input(
            &format!("code sessions start --on {DEVICE} {PLACE} --launch {LAUNCH}"),
            "Fix the failing tests.",
        )
        .await
        .succeeds()
        .says(&format!("--launch {LAUNCH}"));
    let input = start_input(&hub);
    assert_eq!(input["launch"], LAUNCH);
    assert_eq!(input["device"], DEVICE);
    assert_eq!(input["program"], "codex");
    assert_eq!(input["prompt"], "Fix the failing tests.");
    assert!(input["continues"].is_null(), "{input}");
}

#[tokio::test]
async fn th211_only_a_person_continues_a_session() {
    let hub = FakeHub::start().await;
    hub.answer("HubSessionStart", receipt());
    let line =
        format!("code sessions start --on {DEVICE} {PLACE} --prompt 'Go on.' --continue {SESSION}");
    let refused = hub.operator(API_KEY).run(&line).await;
    assert_ne!(refused.code, 0, "{refused:?}");
    refused.says("person login");
    assert_eq!(hub.operations(), Vec::<String>::new());
    hub.operator(LOGIN).run(&line).await.succeeds();
    assert_eq!(start_input(&hub)["continues"], SESSION);
}

#[tokio::test]
async fn th211_a_start_needs_a_place_and_on_the_hub_it_sends_no_device() {
    let hub = FakeHub::start().await;
    let login = hub.operator(LOGIN);
    let nowhere = login
        .run(&format!("code sessions start {PLACE} --prompt x"))
        .await;
    assert_ne!(nowhere.code, 0, "{nowhere:?}");
    hub.answer(
        "HubSessionStart",
        refusal("UNAVAILABLE", "A session cannot start on the hub yet."),
    );
    let run = login
        .run(&format!("code sessions start --on-hub {PLACE} --prompt x"))
        .await;
    assert_ne!(run.code, 0, "{run:?}");
    assert!(start_input(&hub)["device"].is_null());
    assert!(start_input(&hub).get("persistWorkspace").is_none());
}

#[tokio::test]
async fn saved_checkouts_require_supervised_hub_sessions() {
    let hub = FakeHub::start().await;
    let line =
        format!("code sessions start --on-hub --hub-load {PLACE} --prompt x --persist-workspace");
    hub.answer("HubSessionStart", refusal("UNAVAILABLE", "No runner."));
    hub.operator(LOGIN).run(&line).await;
    assert_eq!(start_input(&hub)["persistWorkspace"], true);
    assert_eq!(start_input(&hub)["access"], "ask");
    hub.operator(LOGIN)
        .run(&format!("{line} --access full_access"))
        .await
        .says("require --access ask");
}

/// `anima code sessions start --any-device` with `extra` flags, a program, a project and a prompt.
async fn start_anywhere(hub: &FakeHub, extra: &str) -> crate::kit::Outcome {
    let line = format!(
        "code sessions start --any-device {extra} --program claude_code \
         --project github.com/acme/app --prompt x"
    );
    hub.operator(LOGIN).run(&line).await
}

#[tokio::test]
async fn thr_291_any_device_takes_no_node_and_no_folder() {
    let hub = FakeHub::start().await;
    for extra in [format!("--on {DEVICE}"), "--folder /work/app".to_owned()] {
        let run = start_anywhere(&hub, &extra).await;
        assert_ne!(run.code, 0, "{extra}: {run:?}");
    }
    assert!(hub.operations().is_empty(), "a refused flag sends nothing");
}

#[tokio::test]
async fn thr_291_any_device_lets_the_hub_pick_and_shows_when_no_machine_can() {
    let hub = FakeHub::start().await;
    hub.answer(
        "HubSessionStart",
        refusal("UNAVAILABLE", "No machine can take this session now."),
    );
    let run = start_anywhere(&hub, "--hub-load").await;
    assert_ne!(run.code, 0, "{run:?}");
    run.says("No machine can take this session now.");
    let input = start_input(&hub);
    assert_eq!(input["anyDevice"], true, "{input}");
    assert_eq!(input["hubLoad"], true, "{input}");
    assert!(input["device"].is_null(), "{input}");
    assert!(input["folder"].is_null(), "{input}");
}
