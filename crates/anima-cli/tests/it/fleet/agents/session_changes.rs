//! `anima code sessions import`, `forget` and `start` (TH211, Section 6.16.1, R-770).

use serde_json::{Value, json};

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data, refusal};

const LOGIN: &str = "login-token-for-session-change-tests";
const API_KEY: &str = "anima_apikeyforsessionchangetests0123456";
const DEVICE: &str = "0190a000-0000-7000-8002-00000000000a";
const SESSION: &str = "0190a000-0000-7000-800a-0000000000a1";
const LAUNCH: &str = "0190a000-0000-7000-800b-0000000000b1";

fn anima(hub: &FakeHub, token: &str) -> Anima {
    Anima::new()
        .with("ANIMA_TOKEN", token)
        .with("ANIMA_HUB", &hub.origin)
}

fn receipt() -> Value {
    data(json!({ "startAgentSession": {
        "launch": LAUNCH, "state": "queued", "cause": null, "thread": null,
        "binding": "waiting", "firstCommand": "0190a000-0000-7000-800c-0000000000c1" } }))
}

fn start_input(hub: &FakeHub) -> Value {
    hub.seen()
        .into_iter()
        .find(|request| request.operation == "HubSessionStart")
        .expect("a start")
        .variables["input"]
        .clone()
}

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
    let run = anima(&hub, API_KEY)
        .run(&["code", "sessions", "import", SESSION])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(
        run.stdout.contains("2026-12-08T09:00:00Z"),
        "{}",
        run.stdout
    );
    assert!(
        hub.seen()
            .iter()
            .all(|request| request.operation != "HubSessionContent")
    );

    let hub = FakeHub::start().await;
    hub.answer(
        "HubSessionImport",
        refusal("NOT_FOUND", "No session reference has this ID."),
    );
    let missing = anima(&hub, API_KEY)
        .run(&["code", "sessions", "import", SESSION])
        .await;
    assert_eq!(missing.code, 3, "{missing:?}");
}

#[tokio::test]
async fn th211_forget_says_whether_the_session_was_in_the_inbox() {
    let hub = FakeHub::start().await;
    hub.answer(
        "HubSessionForget",
        data(json!({ "removeAgentSessionImport": false })),
    );
    let run = anima(&hub, API_KEY)
        .run(&["code", "sessions", "forget", SESSION])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(
        run.stderr.contains("was not in the inbox"),
        "{}",
        run.stderr
    );

    hub.answer(
        "HubSessionReferences",
        data(json!({ "agentSessionReferences": {
            "nodes": [], "pageInfo": { "hasNextPage": false, "endCursor": null } } })),
    );
    let listed = anima(&hub, API_KEY)
        .run(&["code", "sessions", "list", "--imported"])
        .await;
    assert_eq!(listed.code, 0, "{listed:?}");
    let asked = hub
        .seen()
        .into_iter()
        .find(|request| request.operation == "HubSessionReferences")
        .expect("a list");
    assert_eq!(asked.variables["imported"], true);
}

#[tokio::test]
async fn th211_start_reads_the_prompt_from_standard_input_and_keeps_the_launch() {
    let hub = FakeHub::start().await;
    hub.answer("HubSessionStart", receipt());
    let run = anima(&hub, API_KEY)
        .run_with_input(
            &[
                "code",
                "sessions",
                "start",
                "--on",
                DEVICE,
                "--program",
                "codex",
                "--project",
                "github.com/acme/app",
                "--launch",
                LAUNCH,
            ],
            "Fix the failing tests.",
        )
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(
        run.stderr.contains(&format!("--launch {LAUNCH}")),
        "{}",
        run.stderr
    );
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
    let refused = anima(&hub, API_KEY)
        .run(&[
            "code",
            "sessions",
            "start",
            "--on",
            DEVICE,
            "--program",
            "codex",
            "--project",
            "github.com/acme/app",
            "--prompt",
            "Go on.",
            "--continue",
            SESSION,
        ])
        .await;
    assert_ne!(refused.code, 0, "{refused:?}");
    assert!(
        refused.stderr.contains("person login"),
        "{}",
        refused.stderr
    );
    assert!(
        hub.seen()
            .iter()
            .all(|request| request.operation != "HubSessionStart")
    );

    let continued = anima(&hub, LOGIN)
        .run(&[
            "code",
            "sessions",
            "start",
            "--on",
            DEVICE,
            "--program",
            "codex",
            "--project",
            "github.com/acme/app",
            "--prompt",
            "Go on.",
            "--continue",
            SESSION,
        ])
        .await;
    assert_eq!(continued.code, 0, "{continued:?}");
    assert_eq!(start_input(&hub)["continues"], SESSION);
}

#[tokio::test]
async fn th211_a_start_needs_a_place_and_on_the_hub_it_sends_no_device() {
    let hub = FakeHub::start().await;
    let nowhere = anima(&hub, LOGIN)
        .run(&[
            "code",
            "sessions",
            "start",
            "--program",
            "codex",
            "--project",
            "github.com/acme/app",
            "--prompt",
            "x",
        ])
        .await;
    assert_ne!(nowhere.code, 0, "{nowhere:?}");
    hub.answer(
        "HubSessionStart",
        refusal("UNAVAILABLE", "A session cannot start on the hub yet."),
    );
    let run = anima(&hub, LOGIN)
        .run(&[
            "code",
            "sessions",
            "start",
            "--on-hub",
            "--program",
            "codex",
            "--project",
            "github.com/acme/app",
            "--prompt",
            "x",
        ])
        .await;
    assert_ne!(run.code, 0, "{run:?}");
    assert!(start_input(&hub)["device"].is_null());
    assert!(start_input(&hub).get("persistWorkspace").is_none());
}

#[tokio::test]
async fn saved_checkouts_require_supervised_hub_sessions() {
    let hub = FakeHub::start().await;
    let mut args = vec![
        "code",
        "sessions",
        "start",
        "--on-hub",
        "--hub-load",
        "--program",
        "codex",
        "--project",
        "github.com/acme/app",
        "--prompt",
        "x",
        "--persist-workspace",
    ];
    hub.answer("HubSessionStart", refusal("UNAVAILABLE", "No runner."));
    anima(&hub, LOGIN).run(&args).await;
    assert_eq!(start_input(&hub)["persistWorkspace"], true);
    assert_eq!(start_input(&hub)["access"], "ask");
    args.extend(["--access", "full_access"]);
    let denied = anima(&hub, LOGIN).run(&args).await;
    assert!(denied.stderr.contains("require --access ask"), "{denied:?}");
}

/// `anima code sessions start --any-device` with `extra` flags, a program, a project and a prompt.
async fn start_anywhere(hub: &FakeHub, extra: &[&str]) -> crate::kit::Outcome {
    let mut args = vec!["code", "sessions", "start", "--any-device"];
    args.extend_from_slice(extra);
    args.extend_from_slice(&[
        "--program",
        "claude_code",
        "--project",
        "github.com/acme/app",
        "--prompt",
        "x",
    ]);
    anima(hub, LOGIN).run(&args).await
}

#[tokio::test]
async fn thr_291_any_device_takes_no_node_and_no_folder() {
    let hub = FakeHub::start().await;
    let both = start_anywhere(&hub, &["--on", DEVICE]).await;
    assert_ne!(both.code, 0, "{both:?}");
    let with_folder = start_anywhere(&hub, &["--folder", "/work/app"]).await;
    assert_ne!(with_folder.code, 0, "{with_folder:?}");
    assert!(hub.seen().is_empty(), "a refused flag sends nothing");
}

#[tokio::test]
async fn thr_291_any_device_lets_the_hub_pick_and_shows_when_no_machine_can() {
    let hub = FakeHub::start().await;
    hub.answer(
        "HubSessionStart",
        refusal("UNAVAILABLE", "No machine can take this session now."),
    );
    let run = start_anywhere(&hub, &["--hub-load"]).await;
    assert_ne!(run.code, 0, "{run:?}");
    assert!(
        run.stderr.contains("No machine can take this session now."),
        "{}",
        run.stderr
    );
    let input = start_input(&hub);
    assert_eq!(input["anyDevice"], true, "{input}");
    assert_eq!(input["hubLoad"], true, "{input}");
    assert!(input["device"].is_null(), "{input}");
    assert!(input["folder"].is_null(), "{input}");
}
