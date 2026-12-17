//! TH232. Only the person can stage files. They go to exactly one live command.
use super::{
    Daemons, LAUNCH, PERMITTED, PVE_01, START, offer, post, pushing_now, retained::active, start,
};
use crate::daemon::harness::api_key;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use sqlx::PgPool;

const UPLOAD: &str = "mutation($input:AgentThreadPartInput!){uploadAgentThreadPart(input:$input)}";
const BATCH: &str = "aabbccdd-1234-4567-a123-101010101010";
const SEND: &str =
    "mutation($input:AgentThreadPromptInput!){sendAgentThreadPrompt(input:$input){command state}}";

fn chunk() -> Value {
    json!({"input":{"batch":BATCH,"part":0,"total":1,"name":"synthetic.txt","mime":"text/plain","size":5,"offset":0,"bytes":"aGVsbG8="}})
}

async fn upload(hub: &Daemons, pool: &PgPool) -> String {
    let key = api_key(hub, "WRITE", pushing_now(pool).await).await;
    let denied = hub.graphql(Some(&key), UPLOAD, chunk()).await;
    assert_eq!(
        denied["errors"][0]["extensions"]["code"], "FORBIDDEN",
        "{denied}"
    );
    for _ in 0..2 {
        let reply = hub.operate(UPLOAD, chunk()).await;
        assert_eq!(reply["data"]["uploadAgentThreadPart"], true, "{reply}");
    }
    let mut changed = chunk();
    changed["input"]["name"] = json!("renamed.txt");
    assert!(hub.operate(UPLOAD, changed).await["errors"].is_array());
    let sealed: Vec<u8> =
        sqlx::query_scalar("SELECT sealed FROM agent_threads.native_prompt_parts")
            .fetch_one(pool)
            .await
            .unwrap();
    assert!(!String::from_utf8_lossy(&sealed).contains("synthetic.txt"));
    key
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn first_prompt_claims_all_parts_once_without_changing_text_only_retries(pool: PgPool) {
    let hub = Daemons::at(&pool, pushing_now(&pool).await).await;
    let token = hub.token_for(PVE_01).await;
    assert_eq!(
        post(&hub, &token, "/work/v1/claim", offer()).await.0,
        StatusCode::NO_CONTENT
    );
    let mut input = start(LAUNCH);
    input["input"]["files"] = json!(BATCH);
    let denied = hub.operate(START, input.clone()).await;
    assert_eq!(
        denied["errors"][0]["extensions"]["code"], "FILES_UNAVAILABLE",
        "{denied}"
    );
    let _ = upload(&hub, &pool).await;
    let reply = hub.operate(START, input.clone()).await;
    let first = &reply["data"]["startAgentThread"]["firstCommand"];
    assert!(first.is_string(), "{reply}");
    assert_eq!(hub.operate(START, input).await, reply);
    assert!(hub.operate(START, start(LAUNCH)).await["errors"].is_array());
    let bound: String =
        sqlx::query_scalar("SELECT command_id FROM agent_threads.native_prompt_parts")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(first, &json!(bound));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn native_followup_closes_and_scrubs_parts(pool: PgPool) {
    let hub = Daemons::at(&pool, pushing_now(&pool).await).await;
    let token = hub.token_for(PVE_01).await;
    let (first, thread) = active(&hub, &token).await;
    let initial = poll_files(&hub, &token).await;
    assert_eq!(initial["commands"][0]["id"], first);
    record(&hub, &token, &first).await;
    let key = upload(&hub, &pool).await;
    let mut input =
        json!({"input":{"thread":thread,"command":"c-files","prompt":"Synthetic","files":BATCH}});

    let denied = hub.graphql(Some(&key), SEND, input.clone()).await;
    assert_eq!(denied["errors"][0]["extensions"]["code"], "FORBIDDEN");
    let receipt = hub.operate(SEND, input.clone()).await;
    assert_eq!(
        receipt["data"]["sendAgentThreadPrompt"]["state"], "waiting",
        "{receipt}"
    );
    input["input"]["command"] = json!("other");
    assert!(hub.operate(SEND, input).await["errors"].is_array());
    let reply = poll_files(&hub, &token).await;
    let delivered = &reply["commands"][0];
    assert_eq!(delivered["id"], "c-files");
    assert_eq!(delivered["parts"][0]["bytes"], "aGVsbG8=");
    record(&hub, &token, &delivered["id"]).await;
    let status = hub
        .operate(
            "query($device:ID!){agentThreadConnection(device:$device){lastPollAt fresh files}}",
            json!({"device":PVE_01}),
        )
        .await;
    let channel = &status["data"]["agentThreadConnection"];
    assert_eq!(channel["files"], true, "{status}");
    assert_eq!(channel["fresh"], true);
    assert!(channel["lastPollAt"].is_string());
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM agent_threads.native_prompt_parts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
}
async fn record(hub: &Daemons, token: &str, id: &Value) {
    assert_eq!(
        post(
            hub,
            token,
            "/work/v1/command-result",
            json!({"id":id,"outcome":"recorded","cause":null})
        )
        .await
        .0,
        StatusCode::OK
    );
}

async fn poll_files(hub: &Daemons, token: &str) -> Value {
    let request = Request::post("/work/v1/commands")
        .header("x-anima-native-files", "1")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {token}"))
        .body(Body::from(json!({"device":PVE_01}).to_string()))
        .unwrap();
    let (status, body) = hub.send(request, PERMITTED).await;
    assert_eq!(status, StatusCode::OK);
    let reply: Value = serde_json::from_str(&body).unwrap();
    reply
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn legacy_poll_blocks_file_submission_and_still_accepts_plain_prompts(pool: PgPool) {
    let hub = Daemons::at(&pool, pushing_now(&pool).await).await;
    let token = hub.token_for(PVE_01).await;
    let (first, thread) = active(&hub, &token).await;
    let (_, initial) = post(&hub, &token, "/work/v1/commands", json!({"device":PVE_01})).await;
    assert_eq!(initial["commands"][0]["id"], first);
    record(&hub, &token, &first).await;
    let _ = upload(&hub, &pool).await;
    let input = json!({"input":{"thread":thread,"command":"requires-files","prompt":"Synthetic","files":BATCH}});
    let error = hub.operate(SEND, input).await;
    assert_eq!(
        error["errors"][0]["extensions"]["code"], "FILES_UNSUPPORTED",
        "{error}"
    );
    let text = json!({"input":{"thread":thread,"command":"plain","prompt":"Text only"}});
    let sent = hub.operate(SEND, text).await;
    assert_eq!(
        sent["data"]["sendAgentThreadPrompt"]["state"], "waiting",
        "{sent}"
    );
}
