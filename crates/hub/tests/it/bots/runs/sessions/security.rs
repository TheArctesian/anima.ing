//! The proofs of the security read of TH210 (docs/research/bots/th210-security-read.md): each
//! test failed before its fix.

use std::time::Duration;

use anima_runner_channel::{
    frame,
    message::{FromHub, decode_from_hub},
};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::super::{Scene, started};
use super::{
    COMMAND, CONTROL, LAUNCH, LAUNCH_ID, NEXT_PROMPT, PROMPT, SECRET_PROMPT, START, code, input,
    until,
};

/// A started session on the hub, bound to its thread, with `offer` live; gives the run.
async fn live_session(scene: &mut Scene, offer: Value) -> String {
    let first = scene.bots.post(START, input(SECRET_PROMPT)).await;
    assert!(first["errors"].is_null(), "{first}");
    let start = started(scene).await;
    let run = start.run.to_string();
    scene
        .send(&json!({"type": "state", "run": run, "state": "running"}))
        .await;
    let summary = json!({"runnerId": run, "program": "codex", "state": "working", "title": "session",
        "startedAt": "2026-12-09T10:00:00Z", "activityAt": "2026-12-09T10:00:01Z", "revision": 1});
    let entry = json!({"sequence": 1, "content": {"change": "state", "state": "working"}});
    scene.send(&json!({"type": "events", "run": run, "sequence": 1, "summary": summary, "entries": [entry]})).await;
    assert_eq!(scene.acked().await, (start.run, 1));
    until(scene, (LAUNCH, LAUNCH_ID), |data| {
        data["agentThreadLaunch"]["binding"] == "bound"
    })
    .await;
    scene
        .send(&json!({"type": "offer", "run": run, "offer": offer}))
        .await;
    until(scene, (CONTROL, &run), |data| {
        !data["agentThreadControl"]["offer"].is_null()
    })
    .await;
    run
}

/// Finding 2: a `commandResult` that reaches the hub before the transaction of its command
/// commits updated no row, so the receipt stayed `delivered`. The receipt now commits before the
/// frame leaves. A deferred trigger stands in for a slow commit (a loaded small hub).
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th210_a_result_soon_after_the_send_is_recorded(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let offer = json!({"process": "p1", "revision": 1, "actions": ["prompt", "stop"],
        "stopTargets": [{"kind": "end", "process": "p1"}], "requests": []});
    let run = live_session(&mut scene, offer).await;
    sqlx::query(
        "CREATE FUNCTION public.slow_commit() RETURNS trigger LANGUAGE plpgsql AS \
         $$ BEGIN PERFORM pg_sleep(1); RETURN NULL; END $$",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "CREATE CONSTRAINT TRIGGER slow_commit AFTER INSERT ON agent_threads.remote_commands \
         DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION public.slow_commit()",
    )
    .execute(&pool)
    .await
    .unwrap();
    let prompt = json!({ "input": { "command": "race-1", "thread": run, "prompt": NEXT_PROMPT } });
    let Scene { bots, runner, .. } = &mut scene;
    let answer = async {
        loop {
            let body = frame::read(&mut *runner).await.unwrap().unwrap();
            if let FromHub::Command(command) = decode_from_hub(&body).unwrap() {
                let result =
                    json!({"type": "commandResult", "id": command.id, "outcome": "recorded"});
                frame::write(&mut *runner, &serde_json::to_vec(&result).unwrap())
                    .await
                    .unwrap();
                return;
            }
        }
    };
    let (sent, ()) = tokio::join!(bots.post(PROMPT, prompt), answer);
    assert_eq!(
        sent["data"]["sendAgentThreadPrompt"]["state"], "delivered",
        "{sent}"
    );
    let mut state = Value::Null;
    for _ in 0..300 {
        let read = scene.bots.post(COMMAND, json!({ "id": "race-1" })).await;
        state = read["data"]["agentThreadCommand"]["state"].clone();
        if state == "recorded" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(
        state, "recorded",
        "the runner recorded the prompt, the receipt never says so"
    );
}

/// Finding 1: a request that declares an AI agent (`anima-actor: agent`, LOG-016), with the
/// person's login token, answers a request of a program on the hub; R-NEW-hubsessions item 3 keeps
/// the answer Person only, and `writer` itself counts such a request as unattended.
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th210_a_declared_agent_cannot_answer_a_request_on_the_hub(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let offer = json!({"process": "p1", "revision": 1, "actions": ["answer", "stop"],
        "stopTargets": [{"kind": "end", "process": "p1"}],
        "requests": [{"kind": "approval", "id": "r1", "subject": "rm -rf build",
            "details": "rm -rf build", "decisions": ["allow_once", "decline"], "rules": []}]});
    let run = live_session(&mut scene, offer).await;
    let answer = json!({ "input": { "command": "agent-a1", "thread": run, "process": "p1",
        "revision": 1, "request": "r1", "answer": { "kind": "approval", "decision": "allow_once" } } });
    let query = "mutation($input: AgentThreadAnswerInput!) { answerAgentThreadRequest(input: $input) \
        { command state cause } }";
    let answered = scene.bots.as_agent(query, answer).await;
    assert_eq!(
        code(&answered),
        "FORBIDDEN",
        "an AI agent approved a command of the program on the hub: {answered}"
    );
}

/// Finding 3: the foreign key of `remote_commands` to `launches` is (account, device, launch) with
/// MATCH SIMPLE, so a row with the placement `hub` (device NULL) is checked against no launch.
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th210_a_hub_command_must_name_a_launch(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let first = scene.bots.post(START, input(SECRET_PROMPT)).await;
    assert!(first["errors"].is_null(), "{first}");
    started(&mut scene).await;
    let moved = sqlx::query(
        "UPDATE agent_threads.remote_commands SET launch_id = gen_random_uuid() WHERE placement = 'hub'",
    )
    .execute(&pool)
    .await;
    assert!(
        moved.is_err(),
        "a command on the hub points at a launch that does not exist: {:?}",
        moved.map(|done| done.rows_affected())
    );
}

/// The evidence and the closed control of the launch `launch`.
async fn launch_state(pool: &PgPool, launch: &str) -> (Option<String>, bool) {
    sqlx::query_as(
        "SELECT evidence, control_closed FROM agent_threads.launches WHERE launch_id = $1::uuid",
    )
    .bind(launch)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Finding 4: the end of the orphans at the start of the hub ran after the runner took sessions,
/// so a session started in between was ended while its run went on. The hub now ends the open
/// sessions first and takes new ones after: here a second start of the hub ends the session of
/// the first, and a session started after it stays.
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th210_the_hub_ends_its_orphans_before_it_takes_a_session(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let first = scene.bots.post(START, input(SECRET_PROMPT)).await;
    assert!(first["errors"].is_null(), "{first}");
    started(&mut scene).await;
    let open = launch_state(&pool, LAUNCH_ID).await;
    scene.starter.take_sessions().await;
    let ended = launch_state(&pool, LAUNCH_ID).await;
    assert_ne!(ended, open, "the session from before the start ends");
    let after = "0190c000-0000-7000-8000-000000000211";
    let mut next = input(NEXT_PROMPT);
    next["input"]["launch"] = json!(after);
    let second = scene.bots.post(START, next).await;
    assert!(second["errors"].is_null(), "{second}");
    started(&mut scene).await;
    assert_eq!(
        launch_state(&pool, after).await.0,
        None,
        "a session of this hub stays"
    );
}
