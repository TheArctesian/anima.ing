//! The Write tier of prompt and stop (TH208, OD-THR152 A): a key of scope WRITE may send a prompt
//! to and stop any thread; an answer stays person only.

use serde_json::json;
use sqlx::PgPool;

use super::session_starts::{code, ready};
use crate::daemon::harness::{api_key, pushing_now};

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
