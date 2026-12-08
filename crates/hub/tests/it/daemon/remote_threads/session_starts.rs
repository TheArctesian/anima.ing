//! `startAgentSession` and the Write tier of prompt and stop (TH208, Section 6.16.1,
//! R-NEW-codev6h): a write token starts a new session on a node through the start path of
//! `startAgentThread`; only the person continues one (OD-THR149 A); a start with no person
//! present needs "takes work" (OD-THR150 B); a start on the hub waits for TH210 (OD-THR151 A);
//! no prompt reaches the audit log, the events or the process log.

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{PROJECT, post};
use crate::{
    daemon::{
        batches::{cpu_batch, time},
        harness::{Daemons, PERMITTED, PVE_01, api_key, pushing_now},
    },
    logs::Capture,
};

const START: &str = "mutation($input: AgentSessionStartInput!) {
    startAgentSession(input: $input) { launch state binding firstCommand }
}";
const SECRET_PROMPT: &str = "Synthetic session prompt 7f3a";

/// The repository `github.com/acme/app` of the project that the node offers.
async fn project(pool: &PgPool) {
    sqlx::query("INSERT INTO projects.projects (id, slug, name, created_at) VALUES ($1::uuid, 'app', 'app', now())")
        .bind(PROJECT)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO projects.repositories (id, project_id, forge, external_id, full_name, html_url, \
         private, archived, fork, original, first_seen_at, updated_at) \
         VALUES (gen_random_uuid(), $1::uuid, 'github', '7', 'Acme/App', 'https://github.com/acme/app', \
         false, false, false, '{}', now(), now())",
    )
    .bind(PROJECT)
    .execute(pool)
    .await
    .unwrap();
}

/// A claim of the node with "Threads may start here" on and the switch "takes work" as `switch`.
fn claim(switch: &str) -> Value {
    json!({
        "device": PVE_01, "switch": switch, "threads": "on",
        "types": ["agent_thread"], "kinds": ["person"], "os": "linux", "architecture": "x86_64",
        "free": {"slots": 1, "memoryBytes": 0, "diskBytes": 0},
        "threadTargets": [{"project": PROJECT, "folder": "/var/code/example", "program": "codex"}]
    })
}

fn start(launch: &str, extra: &Value) -> Value {
    let mut input = json!({
        "launch": launch, "device": PVE_01, "program": "codex",
        "project": "github.com/acme/app", "prompt": SECRET_PROMPT,
    });
    for (key, value) in extra.as_object().unwrap() {
        input[key] = value.clone();
    }
    json!({ "input": input })
}

fn code(reply: &Value) -> &Value {
    &reply["errors"][0]["extensions"]["code"]
}

/// The operator's own login with the header that declares an AI agent (LOG-016).
async fn as_agent(daemons: &Daemons, variables: Value) -> Value {
    let body = json!({ "query": START, "variables": variables }).to_string();
    let request = Request::post("/graphql")
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", daemons.operator),
        )
        .header("anima-actor", "agent")
        .body(Body::from(body))
        .unwrap();
    let (status, text) = daemons.send(request, PERMITTED).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    serde_json::from_str(&text).unwrap()
}

async fn ready(pool: &PgPool, switch: &str) -> (Daemons, String) {
    project(pool).await;
    let daemons = Daemons::at(pool, pushing_now(pool).await).await;
    let token = daemons.token_for(PVE_01).await;
    let (status, _) = post(&daemons, &token, "/work/v1/claim", claim(switch)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    (daemons, token)
}

async fn logged(pool: &PgPool) -> String {
    sqlx::query_scalar(
        "SELECT coalesce(string_agg(t, ' '), '') FROM ( \
         SELECT message AS t FROM events.event_log UNION ALL \
         SELECT change::text FROM events.audit_log) logs",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn th208_a_write_key_starts_a_new_session_and_cannot_continue_one(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber =
        anima_hub::fleet::events::process_log::subscriber("debug", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    let (daemons, token) = ready(&pool, "on").await;
    let key = api_key(&daemons, "WRITE", pushing_now(&pool).await).await;

    let launch = "00000000-0000-4000-8000-000000000a01";
    let started = daemons
        .graphql(Some(&key), START, start(launch, &json!({})))
        .await;
    assert_eq!(
        started["data"]["startAgentSession"]["state"], "queued",
        "{started}"
    );
    let retry = daemons
        .graphql(Some(&key), START, start(launch, &json!({})))
        .await;
    assert_eq!(
        retry["data"]["startAgentSession"]["firstCommand"],
        started["data"]["startAgentSession"]["firstCommand"],
        "a retry with the same launch makes one launch"
    );
    let (status, work) = post(&daemons, &token, "/work/v1/claim", claim("on")).await;
    assert_eq!(status, StatusCode::OK, "{work}");
    assert_eq!(work["parameters"]["folder"], "/var/code/example");
    assert_eq!(work["parameters"]["access"], "full_access");
    assert_eq!(work["parameters"]["unattended"], true);
    assert!(work["parameters"].get("session").is_none());
    assert!(!work.to_string().contains(SECRET_PROMPT));

    let continued = daemons
        .graphql(
            Some(&key),
            START,
            start(
                "00000000-0000-4000-8000-000000000a02",
                &json!({ "continues": "00000000-0000-4000-8000-0000000000ff" }),
            ),
        )
        .await;
    assert_eq!(code(&continued), "FORBIDDEN", "{continued}");
    let by_agent = as_agent(
        &daemons,
        start(
            "00000000-0000-4000-8000-000000000a03",
            &json!({ "continues": "00000000-0000-4000-8000-0000000000ff" }),
        ),
    )
    .await;
    assert_eq!(code(&by_agent), "FORBIDDEN", "{by_agent}");

    let audit = logged(&pool).await;
    assert!(
        audit.contains("\"unattended\": true") || audit.contains("\"unattended\":true"),
        "{audit}"
    );
    assert!(!audit.contains(SECRET_PROMPT), "{audit}");
    assert!(
        !capture.text().contains(SECRET_PROMPT),
        "the process log holds no prompt"
    );
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn th208_a_start_with_no_person_present_needs_takes_work(pool: PgPool) {
    let (daemons, _) = ready(&pool, "off").await;
    let key = api_key(&daemons, "WRITE", pushing_now(&pool).await).await;
    let by_key = daemons
        .graphql(
            Some(&key),
            START,
            start("00000000-0000-4000-8000-000000000b01", &json!({})),
        )
        .await;
    assert_eq!(code(&by_key), "target_unavailable", "{by_key}");
    let by_agent = as_agent(
        &daemons,
        start("00000000-0000-4000-8000-000000000b02", &json!({})),
    )
    .await;
    assert_eq!(code(&by_agent), "target_unavailable", "{by_agent}");
    let by_person = daemons
        .operate(
            START,
            start(
                "00000000-0000-4000-8000-000000000b03",
                &json!({ "folder": "/var/code/example", "access": "ask" }),
            ),
        )
        .await;
    assert_eq!(
        by_person["data"]["startAgentSession"]["state"], "queued",
        "a person does not need takes work: {by_person}"
    );
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn th208_a_start_on_the_hub_is_unavailable_and_a_read_key_is_refused(pool: PgPool) {
    let (daemons, _) = ready(&pool, "on").await;
    let on_hub = daemons
        .operate(
            START,
            start(
                "00000000-0000-4000-8000-000000000c01",
                &json!({ "device": null }),
            ),
        )
        .await;
    assert_eq!(code(&on_hub), "UNAVAILABLE", "{on_hub}");
    let with_folder = daemons
        .operate(
            START,
            start(
                "00000000-0000-4000-8000-000000000c02",
                &json!({ "device": null, "folder": "/var/code/example" }),
            ),
        )
        .await;
    assert_eq!(code(&with_folder), "VALIDATION", "{with_folder}");
    let reader = api_key(&daemons, "READ", pushing_now(&pool).await).await;
    let refused = daemons
        .graphql(
            Some(&reader),
            START,
            start("00000000-0000-4000-8000-000000000c03", &json!({})),
        )
        .await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    let unknown_project = daemons
        .operate(
            START,
            start(
                "00000000-0000-4000-8000-000000000c04",
                &json!({ "project": "github.com/acme/other" }),
            ),
        )
        .await;
    assert_eq!(code(&unknown_project), "VALIDATION", "{unknown_project}");
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn th208_the_person_continues_an_imported_session_of_that_node(pool: PgPool) {
    let (daemons, token) = ready(&pool, "on").await;
    let now = pushing_now(&pool).await;
    let mut batch = cpu_batch(PVE_01, now, 5.0);
    batch["sessionReferences"] = json!({ "revision": 1, "sessions": [{
        "program": "codex", "id": "s-019a", "repository": "github.com/acme/app",
        "title": "A title", "startedAt": time(now), "activityAt": time(now) }] });
    assert_eq!(daemons.push(&token, &batch).await.0, StatusCode::OK);
    let listed = daemons
        .operate("{ agentSessionReferences { nodes { id } } }", json!({}))
        .await;
    let reference = listed["data"]["agentSessionReferences"]["nodes"][0]["id"].clone();

    let not_imported = daemons
        .operate(
            START,
            start(
                "00000000-0000-4000-8000-000000000d01",
                &json!({ "continues": reference }),
            ),
        )
        .await;
    assert_eq!(code(&not_imported), "VALIDATION", "{not_imported}");
    daemons
        .operate(
            "mutation($id: ID!) { importAgentSession(reference: $id) { id } }",
            json!({ "id": reference }),
        )
        .await;
    let other_program = daemons
        .operate(
            START,
            start(
                "00000000-0000-4000-8000-000000000d02",
                &json!({ "continues": reference, "program": "claude_code", "folder": "/var/code/example" }),
            ),
        )
        .await;
    assert_eq!(code(&other_program), "VALIDATION", "{other_program}");
    let continued = daemons
        .operate(
            START,
            start(
                "00000000-0000-4000-8000-000000000d03",
                &json!({ "continues": reference }),
            ),
        )
        .await;
    assert_eq!(
        continued["data"]["startAgentSession"]["state"], "queued",
        "{continued}"
    );
    let (status, work) = post(&daemons, &token, "/work/v1/claim", claim("on")).await;
    assert_eq!(status, StatusCode::OK, "{work}");
    assert_eq!(work["parameters"]["session"], "s-019a");
    assert!(work["parameters"].get("unattended").is_none());
}

#[sqlx::test(
    migrations = "./migrations",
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
