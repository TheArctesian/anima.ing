//! Task TH210 with a throwaway PostgreSQL and the runner played by the test on the real socket of
//! the hub: `startAgentSession` with no device is a run of kind `session` on the runner of the hub,
//! with the receipts of K10 Section 6.5 (one run for each launch ID, `LAUNCH_CONFLICT`), the gates
//! of a run of a bot (R-780), a prompt and a stop that reach the run in a `command`
//! with its `commandResult`, and no prompt, sign-in or token in the audit log (LOG-007).

use std::sync::atomic::Ordering;
use std::time::Duration;

use anima_runner_channel::message::{FromHub, RunKind, from_hub::Payload};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Scene, started};
use crate::bots::github::GIT_TOKEN;

mod accounts;
mod security;

const START: &str = "mutation($input: AgentSessionStartInput!) { startAgentSession(input: $input) \
    { launch state cause thread binding firstCommand } }";
const LAUNCH: &str =
    "query($id: ID!) { agentThreadLaunch(launch: $id) { state cause thread binding } }";
const CONTROL: &str =
    "query($id: ID!) { agentThreadControl(thread: $id) { offer { process revision actions } } }";
const PROMPT: &str = "mutation($input: AgentThreadPromptInput!) { sendAgentThreadPrompt(input: $input) \
    { command state cause } }";
const STOP: &str = "mutation($input: AgentThreadStopInput!) { stopAgentThread(input: $input) \
    { command state cause } }";
const COMMAND: &str = "query($id: ID!) { agentThreadCommand(command: $id) { state cause } }";
const LAUNCH_ID: &str = "0190c000-0000-7000-8000-000000000210";
const SECRET_PROMPT: &str = "th210 the first prompt stays out of each log";
const NEXT_PROMPT: &str = "th210 a second prompt for the run";

fn input(prompt: &str) -> Value {
    json!({ "input": { "launch": LAUNCH_ID, "program": "codex", "project": "github.com/acme/repo-1",
        "prompt": prompt } })
}

fn code(answer: &Value) -> String {
    answer["errors"][0]["extensions"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

/// The `command` frame that the hub sends next: its frame ID and its payload.
async fn commanded(scene: &mut Scene) -> (uuid::Uuid, Value) {
    match scene.receive().await {
        FromHub::Command(command) => match command.payload {
            Payload::Other(value) => (command.id, value),
            Payload::Git(_) => panic!("a person's command, not a git token"),
        },
        other => panic!("a command, not {:?}", other.run()),
    }
}

/// Reads `query` until `done` holds of its data.
async fn until(scene: &Scene, (query, id): (&str, &str), done: impl Fn(&Value) -> bool) -> Value {
    let mut last = Value::Null;
    for _ in 0..200 {
        last = scene.bots.post(query, json!({ "id": id })).await;
        if done(&last["data"]) {
            return last;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("not reached: {last}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th210_a_session_on_the_hub_runs_on_its_runner_and_takes_a_prompt_and_a_stop(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let first = scene.bots.post(START, input(SECRET_PROMPT)).await;
    assert!(first["errors"].is_null(), "{first}");
    let receipt = &first["data"]["startAgentSession"];
    assert_eq!(receipt["launch"], LAUNCH_ID);
    let start = started(&mut scene).await;
    assert_eq!(start.kind, RunKind::Session);
    assert_eq!(start.access.as_str(), "full");
    assert_eq!(start.prompt.expose(), SECRET_PROMPT);
    let workspace = start.workspace.as_ref().expect("a worktree of the project");
    assert_eq!(workspace.branch, format!("session/{}", start.run));
    assert_eq!(start.git.as_ref().expect("git").token.expose(), GIT_TOKEN);

    let again = scene.bots.post(START, input(SECRET_PROMPT)).await;
    assert_eq!(
        again["data"]["startAgentSession"]["firstCommand"],
        receipt["firstCommand"]
    );
    assert_eq!(
        scene.github.minted.load(Ordering::SeqCst),
        1,
        "a retry starts no second run"
    );
    let other = scene.bots.post(START, input("a different prompt")).await;
    assert_eq!(
        other["errors"][0]["extensions"]["code"], "LAUNCH_CONFLICT",
        "{other}"
    );

    let run = start.run.to_string();
    scene
        .send(&json!({"type": "state", "run": run, "state": "running"}))
        .await;
    let summary = json!({"runnerId": run, "program": "codex", "state": "working", "title": "session",
        "startedAt": "2026-12-09T10:00:00Z", "activityAt": "2026-12-09T10:00:01Z", "revision": 1});
    let entry = json!({"sequence": 1, "content": {"change": "state", "state": "working"}});
    scene.send(&json!({"type": "events", "run": run, "sequence": 1, "summary": summary, "entries": [entry]})).await;
    assert_eq!(scene.acked().await, (start.run, 1));
    let bound = until(&scene, (LAUNCH, LAUNCH_ID), |data| {
        data["agentThreadLaunch"]["binding"] == "bound"
    })
    .await;
    assert_eq!(bound["data"]["agentThreadLaunch"]["state"], "started");
    assert_eq!(bound["data"]["agentThreadLaunch"]["thread"], json!(run));

    let offer = json!({"process": "p1", "revision": 1, "actions": ["prompt", "stop"],
        "stopTargets": [{"kind": "end", "process": "p1"}], "requests": []});
    scene
        .send(&json!({"type": "offer", "run": run, "offer": offer}))
        .await;
    until(&scene, (CONTROL, &run), |data| {
        !data["agentThreadControl"]["offer"].is_null()
    })
    .await;

    let prompt =
        json!({ "input": { "command": "th210-c1", "thread": run, "prompt": NEXT_PROMPT } });
    let sent = scene.bots.post(PROMPT, prompt).await;
    assert_eq!(
        sent["data"]["sendAgentThreadPrompt"]["state"], "delivered",
        "{sent}"
    );
    let (frame, payload) = commanded(&mut scene).await;
    assert_eq!(payload, json!({"kind": "prompt", "prompt": NEXT_PROMPT}));
    scene
        .send(&json!({"type": "commandResult", "id": frame, "outcome": "recorded"}))
        .await;
    until(&scene, (COMMAND, "th210-c1"), |data| {
        data["agentThreadCommand"]["state"] == "recorded"
    })
    .await;

    let stop = json!({ "input": { "command": "th210-c2", "thread": run, "kind": "end" } });
    let stopped = scene.bots.post(STOP, stop).await;
    assert_eq!(
        stopped["data"]["stopAgentThread"]["state"], "delivered",
        "{stopped}"
    );
    let (_, payload) = commanded(&mut scene).await;
    assert_eq!(
        payload,
        json!({"kind": "stop", "target": {"kind": "end", "process": "p1"}}),
        "a stop by kind takes its target from the offer (R-773)"
    );

    let cleanup = json!({"home": "deleted", "workspace": "deleted", "signIn": "deleted"});
    let result =
        json!({"outcome": "stopped", "cause": "operator", "seconds": 3, "cleanup": cleanup});
    scene
        .send(&json!({"type": "ended", "run": run, "result": result}))
        .await;
    until(&scene, (COMMAND, "th210-c2"), |data| {
        data["agentThreadCommand"]["cause"] == "thread_ended"
    })
    .await;
    let ended = until(&scene, (LAUNCH, LAUNCH_ID), |data| {
        data["agentThreadLaunch"]["cause"] == "thread_ended"
    })
    .await;
    assert_eq!(ended["data"]["agentThreadLaunch"]["binding"], "unavailable");
    for _ in 0..200 {
        if scene.github.revoked.load(Ordering::SeqCst) == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(
        scene.github.revoked.load(Ordering::SeqCst),
        1,
        "the token ends with its run"
    );

    let audit: Vec<String> = sqlx::query_scalar("SELECT change::text FROM events.audit_log")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert!(
        audit
            .iter()
            .any(|entry| entry.contains(r#""place": "hub""#)),
        "{audit:?}"
    );
    for secret in [SECRET_PROMPT, NEXT_PROMPT, GIT_TOKEN, "harness"] {
        assert!(
            audit.iter().all(|entry| !entry.contains(secret)),
            "{secret} in the audit log"
        );
    }
    let stored: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM agent_threads.remote_commands WHERE payload IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        stored, 0,
        "the hub stores no prompt of a session on the hub"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th210_a_start_on_the_hub_has_the_gates_of_a_run_of_a_bot(pool: PgPool) {
    let scene = Scene::new(&pool).await;
    let mut claude = input(SECRET_PROMPT);
    claude["input"]["program"] = json!("claude_code");
    let missing = scene.bots.post(START, claude).await;
    assert_eq!(
        code(&missing),
        "UNAVAILABLE",
        "the program is not installed: {missing}"
    );

    let mut folder = input(SECRET_PROMPT);
    folder["input"]["folder"] = json!("/srv/app");
    assert_eq!(code(&scene.bots.post(START, folder).await), "VALIDATION");

    let mut unknown = input(SECRET_PROMPT);
    unknown["input"]["project"] = json!("github.com/acme/none");
    assert_eq!(code(&scene.bots.post(START, unknown).await), "VALIDATION");

    sqlx::query("DELETE FROM bots.agent_account_values")
        .execute(&pool)
        .await
        .unwrap();
    let unsigned = scene.bots.post(START, input(SECRET_PROMPT)).await;
    assert_eq!(code(&unsigned), "UNAVAILABLE", "{unsigned}");
    assert!(
        unsigned["errors"][0]["message"]
            .as_str()
            .is_some_and(|message| message.contains("HUB_SIGN_IN_MISSING")),
        "{unsigned}"
    );
    let launches: i64 = sqlx::query_scalar("SELECT count(*) FROM agent_threads.launches")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(launches, 0, "a refused gate writes no launch");
    assert_eq!(scene.github.minted.load(Ordering::SeqCst), 0);
}
