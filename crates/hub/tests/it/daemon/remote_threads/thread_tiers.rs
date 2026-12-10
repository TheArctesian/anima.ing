//! The Write tier of prompt and stop (TH208, OD-THR152 A): a key of scope WRITE may send a prompt
//! to and stop any thread, by its ID alone (R-773); an answer stays person only.

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::session_starts::{code, ready};
use super::{LAUNCH, RUNNER, admitted, dispatch, post};
use crate::daemon::{
    batches::{cpu_batch, time},
    harness::{Daemons, PERMITTED, PVE_01, api_key, pushing_now},
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn od_thr152_a_write_key_may_prompt_and_stop_a_thread_but_not_answer(pool: PgPool) {
    let (daemons, _) = ready(&pool, "on").await;
    let key = api_key(&daemons, "WRITE", pushing_now(&pool).await).await;
    let thread = "00000000-0000-4000-8000-0000000000ee";
    let prompt = daemons
        .graphql(
            Some(&key),
            "mutation($input: AgentThreadPromptInput!) { sendAgentThreadPrompt(input: $input) { state } }",
            json!({ "input": { "command": "c-1", "thread": thread, "prompt": "Synthetic" } }),
        )
        .await;
    assert_eq!(
        code(&prompt),
        "THREAD_NOT_FOUND",
        "past the token rule: {prompt}"
    );
    let stop = daemons
        .graphql(
            Some(&key),
            "mutation($input: AgentThreadStopInput!) { stopAgentThread(input: $input) { state } }",
            json!({ "input": { "command": "c-2", "thread": thread,
                "target": { "kind": "end", "process": "p-1" } } }),
        )
        .await;
    assert_eq!(
        code(&stop),
        "THREAD_NOT_FOUND",
        "past the token rule: {stop}"
    );
    let answer = daemons
        .graphql(
            Some(&key),
            "mutation($input: AgentThreadAnswerInput!) { answerAgentThreadRequest(input: $input) { state } }",
            json!({ "input": { "command": "c-3", "thread": thread, "process": "p-1", "revision": 1,
                "request": "r-1", "answer": { "kind": "approval", "decision": "decline" } } }),
        )
        .await;
    assert_eq!(
        code(&answer),
        "FORBIDDEN",
        "an answer stays the person's: {answer}"
    );
}

const STOP: &str =
    "mutation($input: AgentThreadStopInput!) { stopAgentThread(input: $input) { command state } }";

/// A thread bound to `RUNNER` whose live offer can stop turn `turn-1` and end `process-1`, or
/// stop nothing when `stoppable` is false.
async fn live(hub: &Daemons, token: &str, stoppable: bool) -> Value {
    let (_, work) = admitted(hub, token).await;
    let dispatched = post(hub, token, "/work/v1/thread-dispatch", dispatch(&work)).await;
    assert_eq!(dispatched.0, StatusCode::OK, "{}", dispatched.1);
    let now = anima_hub::clock::Clock::now(&*hub.clock);
    let mut batch = cpu_batch(PVE_01, now, 4.0);
    batch["agentThreads"] = json!({"count": 1, "countRevision": 1, "summaries": [{
        "runnerId": RUNNER, "program": "codex", "state": "idle", "title": "Synthetic",
        "startedAt": time(now), "activityAt": time(now), "revision": 1
    }]});
    assert_eq!(hub.push(token, &batch).await.0, StatusCode::OK);
    let evidence = json!({
        "device": PVE_01, "launch": LAUNCH, "work": work["id"], "attempt": 1,
        "outcome": "created", "thread": RUNNER, "cause": null
    });
    let (status, bound) = post(hub, token, "/work/v1/thread-launch-evidence", evidence).await;
    assert_eq!(status, StatusCode::OK, "{bound}");
    let targets = if stoppable {
        json!([{"kind": "interrupt", "process": "process-1", "turn": "turn-1"},
               {"kind": "end", "process": "process-1"}])
    } else {
        json!([])
    };
    let control = json!({"device": PVE_01, "launch": LAUNCH, "runner": RUNNER,
        "offer": {"process": "process-1", "revision": 1, "actions": ["prompt", "stop"],
                  "stopTargets": targets, "requests": []}});
    let reply = post(hub, token, "/work/v1/thread-control", control).await;
    assert_eq!(reply.0, StatusCode::NO_CONTENT, "{}", reply.1);
    bound["thread"].clone()
}

fn by_thread(command: &str, thread: &Value, kind: &str) -> Value {
    json!({ "input": { "command": command, "thread": thread, "kind": kind } })
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn r_codev6k_a_write_key_stops_a_thread_by_its_id_and_never_names_a_process(pool: PgPool) {
    let hub = Daemons::at(&pool, pushing_now(&pool).await).await;
    let token = hub.token_for(PVE_01).await;
    let thread = live(&hub, &token, true).await;
    let key = api_key(&hub, "WRITE", pushing_now(&pool).await).await;
    let stopped = hub
        .graphql(Some(&key), STOP, by_thread("stop-1", &thread, "interrupt"))
        .await;
    assert_eq!(
        stopped["data"]["stopAgentThread"]["state"], "waiting",
        "{stopped}"
    );
    let again = hub
        .graphql(Some(&key), STOP, by_thread("stop-1", &thread, "interrupt"))
        .await;
    assert_eq!(again, stopped, "a retry gives the same receipt");
    let payload: Value = sqlx::query_scalar(
        "SELECT payload FROM agent_threads.remote_commands WHERE command_id = 'stop-1'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        payload,
        json!({"kind": "stop", "target": {"kind": "interrupt", "process": "process-1", "turn": "turn-1"}})
    );

    let both = by_thread("stop-2", &thread, "end");
    let mut both = both;
    both["input"]["target"] = json!({"kind": "end", "process": "process-1"});
    assert_eq!(
        code(&hub.graphql(Some(&key), STOP, both).await),
        "VALIDATION"
    );
    let neither = json!({ "input": { "command": "stop-3", "thread": thread } });
    assert_eq!(
        code(&hub.graphql(Some(&key), STOP, neither).await),
        "VALIDATION"
    );
    let unknown = json!("00000000-0000-4000-8000-0000000000ee");
    let reply = hub
        .graphql(Some(&key), STOP, by_thread("stop-4", &unknown, "end"))
        .await;
    assert_eq!(code(&reply), "THREAD_NOT_FOUND", "{reply}");
    let read = api_key(&hub, "READ", pushing_now(&pool).await).await;
    let reply = hub
        .graphql(Some(&read), STOP, by_thread("stop-5", &thread, "end"))
        .await;
    assert_eq!(code(&reply), "FORBIDDEN", "{reply}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn r_codev6k_a_stop_by_id_of_a_thread_that_runs_nothing_is_target_stale(pool: PgPool) {
    let hub = Daemons::at(&pool, pushing_now(&pool).await).await;
    let token = hub.token_for(PVE_01).await;
    let thread = live(&hub, &token, false).await;
    let key = api_key(&hub, "WRITE", pushing_now(&pool).await).await;
    let reply = hub
        .graphql(Some(&key), STOP, by_thread("stop-1", &thread, "interrupt"))
        .await;
    assert_eq!(code(&reply), "target_stale", "{reply}");
}

const ANSWER: &str = "mutation($input: AgentThreadAnswerInput!) { answerAgentThreadRequest(input: $input) { state } }";

/// The person's login token with `anima-actor: agent` (LOG-016): a declared AI agent.
async fn as_agent(hub: &Daemons, query: &str, variables: Value) -> Value {
    let body = json!({ "query": query, "variables": variables }).to_string();
    let request = Request::post("/graphql")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {}", hub.operator))
        .header("anima-actor", "agent")
        .body(Body::from(body))
        .unwrap();
    serde_json::from_str(&hub.send(request, PERMITTED).await.1).unwrap()
}

/// Security read of TH210: an answer is the person's (MCP-005), also on a node; a login that
/// declares an AI agent is refused before the thread is read.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn th210_a_declared_agent_cannot_answer_a_request_on_a_node(pool: PgPool) {
    let hub = Daemons::at(&pool, pushing_now(&pool).await).await;
    let token = hub.token_for(PVE_01).await;
    let thread = live(&hub, &token, true).await;
    let answer = json!({ "input": { "command": "a-1", "thread": thread, "process": "process-1",
        "revision": 1, "request": "r-1", "answer": { "kind": "approval", "decision": "decline" } } });
    let refused = as_agent(&hub, ANSWER, answer.clone()).await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    let person = hub.operate(ANSWER, answer).await;
    assert_ne!(
        code(&person),
        "FORBIDDEN",
        "the person passes the token rule: {person}"
    );
}
