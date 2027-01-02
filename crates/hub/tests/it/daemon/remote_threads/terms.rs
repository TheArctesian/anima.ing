//! The terms confirmation of an agent program on a device (BOT-038, THR-233 to THR-235, R-737):
//! no start before a person confirmed, the same launch starts after it, and each answer is in the
//! audit log with no prompt and no address of the person.

use serde_json::{Value, json};
use sqlx::PgPool;

use super::session_starts::{as_agent, code, ready};
use crate::daemon::harness::{Daemons, PVE_01, api_key, pushing_now};

const START: &str = "mutation($input: AgentSessionStartInput!) {
    startAgentSession(input: $input) { launch state }
}";
const TERMS: &str = "query($device: ID) {
    agentTerms(device: $device) { program vendor verdict checkedOn url revision confirmedAt }
}";
const ANSWER: &str = "mutation($input: AgentTermsInput!) {
    answerAgentTerms(input: $input) { program confirmedAt }
}";
const LAUNCH: &str = "00000000-0000-4000-8000-0000000c0001";

async fn unconfirmed(pool: &PgPool) -> Daemons {
    let (daemons, _) = ready(pool, "on").await;
    sqlx::query("DELETE FROM agent_threads.terms_confirmations")
        .execute(pool)
        .await
        .unwrap();
    daemons
}

fn start(launch: &str) -> Value {
    json!({ "input": { "launch": launch, "device": PVE_01, "program": "codex",
        "project": "github.com/acme/app", "prompt": "Synthetic terms prompt" } })
}

async fn codex(daemons: &Daemons) -> Value {
    let read = daemons.operate(TERMS, json!({ "device": PVE_01 })).await;
    read["data"]["agentTerms"]
        .as_array()
        .unwrap_or_else(|| panic!("{read}"))
        .iter()
        .find(|row| row["program"] == "codex")
        .unwrap()
        .clone()
}

async fn answer(daemons: &Daemons, answer: &str) -> Value {
    let revision = codex(daemons).await["revision"].clone();
    daemons.operate(ANSWER, input(&revision, answer)).await
}

fn input(revision: &Value, answer: &str) -> Value {
    json!({ "input": { "device": PVE_01, "program": "codex", "revision": revision, "answer": answer } })
}

async fn launches(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM agent_threads.launches")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn thr_233_a_start_waits_for_the_confirmation_and_the_same_launch_then_starts(pool: PgPool) {
    let daemons = unconfirmed(&pool).await;
    let refused = daemons.operate(START, start(LAUNCH)).await;
    let extensions = &refused["errors"][0]["extensions"];
    assert_eq!(extensions["code"], "TERMS_NOT_CONFIRMED", "{refused}");
    assert_eq!(extensions["program"], "codex");
    assert_eq!(extensions["device"], PVE_01);

    let not_now = answer(&daemons, "not_now").await;
    assert_eq!(
        not_now["data"]["answerAgentTerms"]["confirmedAt"],
        Value::Null,
        "{not_now}"
    );
    let still = daemons.operate(START, start(LAUNCH)).await;
    assert_eq!(code(&still), "TERMS_NOT_CONFIRMED", "{still}");
    assert_eq!(launches(&pool).await, 0, "nothing starts before the answer");

    let confirmed = answer(&daemons, "confirm").await;
    assert!(
        confirmed["data"]["answerAgentTerms"]["confirmedAt"].is_string(),
        "{confirmed}"
    );
    let started = daemons.operate(START, start(LAUNCH)).await;
    assert_eq!(
        started["data"]["startAgentSession"]["state"], "queued",
        "{started}"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn thr_235_each_answer_is_audited_and_a_withdrawal_stops_new_starts_only(pool: PgPool) {
    let daemons = unconfirmed(&pool).await;
    for word in ["not_now", "confirm"] {
        answer(&daemons, word).await;
    }
    daemons.operate(START, start(LAUNCH)).await;
    answer(&daemons, "withdraw").await;

    let retry = daemons.operate(START, start(LAUNCH)).await;
    assert_eq!(
        retry["data"]["startAgentSession"]["launch"], LAUNCH,
        "a retry of an admitted start still reads its receipt: {retry}"
    );
    let next = start("00000000-0000-4000-8000-0000000c0002");
    let refused = daemons.operate(START, next).await;
    assert_eq!(code(&refused), "TERMS_NOT_CONFIRMED", "{refused}");

    let entries: Vec<Value> = sqlx::query_scalar(
        "SELECT change -> 'agentTerms' FROM events.audit_log WHERE change ? 'agentTerms' ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let entry = |answer: &str| {
        json!({ "program": "codex", "checkedOn": "2026-11-29", "verdict": "restricted",
            "answer": answer })
    };
    assert_eq!(
        entries,
        [entry("not_now"), entry("confirm"), entry("withdraw")]
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn thr_233_only_a_person_confirms_and_only_the_terms_of_now(pool: PgPool) {
    let daemons = unconfirmed(&pool).await;
    let revision = codex(&daemons).await["revision"].clone();
    let key = api_key(&daemons, "WRITE", pushing_now(&pool).await).await;
    let by_key = daemons
        .graphql(Some(&key), ANSWER, input(&revision, "confirm"))
        .await;
    assert_eq!(code(&by_key), "FORBIDDEN", "{by_key}");
    let by_agent = as_agent(&daemons, ANSWER, input(&revision, "confirm")).await;
    assert_eq!(code(&by_agent), "FORBIDDEN", "{by_agent}");
    let old = daemons
        .operate(
            ANSWER,
            input(&json!("2025-01-01/allowed/documented"), "confirm"),
        )
        .await;
    assert_eq!(code(&old), "CONFLICT", "{old}");
    assert_eq!(codex(&daemons).await["confirmedAt"], Value::Null);

    let by_key = daemons.graphql(Some(&key), START, start(LAUNCH)).await;
    assert_eq!(code(&by_key), "TERMS_NOT_CONFIRMED", "{by_key}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn bot_038_each_program_with_a_terms_row_can_be_confirmed(pool: PgPool) {
    let daemons = unconfirmed(&pool).await;
    let read = daemons.operate(TERMS, json!({ "device": PVE_01 })).await;
    let rows = read["data"]["agentTerms"].as_array().expect("rows").clone();
    assert!(rows.iter().any(|row| row["program"] == "copilot"), "{read}");
    for row in rows {
        let answered = daemons
            .operate(
                ANSWER,
                json!({ "input": { "device": PVE_01, "program": row["program"],
                    "revision": row["revision"], "answer": "confirm" } }),
            )
            .await;
        assert_eq!(answered["errors"], Value::Null, "{answered}");
    }
    let read = daemons.operate(TERMS, json!({ "device": PVE_01 })).await;
    let rows = read["data"]["agentTerms"].as_array().expect("rows");
    assert!(
        rows.iter().all(|row| row["confirmedAt"].is_string()),
        "{read}"
    );
}
