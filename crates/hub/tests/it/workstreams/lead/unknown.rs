//! The one answer to each thread that has no tools (K10 Section 6.5 E), and the wall between two
//! workstreams (WKS-014).

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{Desk, Lead, MOVE, PROPOSE, PROPOSE_DROP, ROUTE, SUMMARISE, input, proposal, question};
use crate::daemon::harness::{DOCKER_HOST, PVE_01};

/// A list and a write of `thread`, which the hub does not know. Both have the same whole answer.
async fn is_unknown(desk: &Desk, thread: Uuid, cause: &str) {
    let write = json!({ "name": SUMMARISE, "arguments": { "text": "Ready." } });
    for ask in [json!({ "list": true }), json!({ "call": write })] {
        let mut body = ask;
        body["device"] = json!(PVE_01);
        body["thread"] = json!(thread);
        let (status, kept, text) = desk.send(&desk.token, ROUTE, &body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{cause}: {text}");
        assert_eq!(text, r#"{"error":"THREAD_UNKNOWN"}"#, "{cause}");
        assert_eq!(kept, "no-store", "{cause}");
    }
}

async fn works(desk: &Desk, lead: &Lead) {
    let (status, tools) = desk.asked(lead.thread, json!({ "list": true })).await;
    assert_eq!(status, StatusCode::OK, "{tools}");
    assert_eq!(tools["tools"].as_array().unwrap().len(), 6, "{tools}");
}

async fn run(pool: &PgPool, change: &str, run: Uuid) {
    sqlx::query(change).bind(run).execute(pool).await.unwrap();
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_014_each_thread_that_leads_nothing_has_the_same_answer(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    works(&desk, &lead).await;
    is_unknown(&desk, Uuid::now_v7(), "no such thread").await;
    is_unknown(&desk, lead.run, "the run in place of its thread").await;

    let of_person = desk.launch().await;
    let of_person = desk.dispatched(of_person).await;
    is_unknown(&desk, of_person, "a thread of the person").await;

    let bot = desk.bot("plain").await;
    let plain = desk.launch().await;
    desk.opened(plain, &bot).await;
    let plain = desk.dispatched(plain).await;
    is_unknown(&desk, plain, "a run of a bot that leads nothing").await;

    // The record says that the run is on a different device than the one that asks.
    let moved = "UPDATE bots.runs SET device_id = '0190a000-0000-7000-8002-000000000002' \
        WHERE run = $1";
    run(&pool, moved, lead.run).await;
    is_unknown(&desk, lead.thread, "a run on a different device").await;
    let back = "UPDATE bots.runs SET device_id = '0190a000-0000-7000-8002-000000000001' \
        WHERE run = $1";
    run(&pool, back, lead.run).await;
    works(&desk, &lead).await;

    let withdrawn = "UPDATE agent_threads.launches SET withdrawn = $2 WHERE launch_id = $1";
    for (value, cause) in [(true, "a thread whose sharing ended"), (false, "")] {
        let changed = sqlx::query(withdrawn).bind(lead.run).bind(value);
        changed.execute(&pool).await.unwrap();
        if value {
            is_unknown(&desk, lead.thread, cause).await;
        }
    }
    works(&desk, &lead).await;

    let ended = "UPDATE bots.runs SET ended_at = started_at, result = 'succeeded', \
        reason = 'completed' WHERE run = $1";
    run(&pool, ended, lead.run).await;
    is_unknown(&desk, lead.thread, "a run that ended").await;
    assert_eq!(desk.get(&lead).await["summary"], Value::Null);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_014_a_different_device_does_not_reach_the_thread(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let other = desk.hub.token_for(DOCKER_HOST).await;
    let own = json!({ "device": DOCKER_HOST, "thread": lead.thread, "list": true });
    let (status, _, text) = desk.send(&other, ROUTE, &own).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(text, r#"{"error":"THREAD_UNKNOWN"}"#);
    let borrowed = json!({ "device": PVE_01, "thread": lead.thread, "list": true });
    let (status, _, text) = desk.send(&other, ROUTE, &borrowed).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{text}");
    let (status, _, text) = desk.send("not-a-token", ROUTE, &borrowed).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{text}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_013_the_tools_end_when_the_person_takes_the_lead_away(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    desk.done(&lead, SUMMARISE, json!({ "text": "One." })).await;
    let mut other = input("Billing");
    other["leadBotId"] = desk.bot("next").await;
    let changed = desk.streams.change(&lead.workstream, 1, other).await;
    assert!(changed["errors"].is_null(), "{changed}");
    is_unknown(&desk, lead.thread, "a different lead").await;
    let changed = desk
        .streams
        .change(&lead.workstream, 2, input("Billing"))
        .await;
    assert!(changed["errors"].is_null(), "{changed}");
    is_unknown(&desk, lead.thread, "no lead").await;
    assert_eq!(desk.get(&lead).await["summary"], "One.");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_014_a_run_does_not_reach_a_different_workstream(pool: PgPool) {
    const FOREIGN: &str = "This workstream has no piece with that ID. Read the workstream again.";
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let own = desk.streams.piece(&lead.workstream, "Own").await;
    let next = desk.leading("other", input("Shop")).await;
    let foreign = desk.streams.piece(&next.workstream, "Foreign").await;
    let before = desk.get(&next).await;

    let mut waits = proposal("k-1");
    waits["waitsFor"] = json!([foreign]);
    let mut about = question("k-2");
    about["pieces"] = json!([own, foreign]);
    for (tool, arguments) in [
        (MOVE, json!({ "piece": foreign })),
        (MOVE, json!({ "piece": own, "after": foreign })),
        (PROPOSE_DROP, json!({ "piece": foreign, "reason": "No." })),
        (PROPOSE, waits),
        (super::ASK, about),
    ] {
        assert_eq!(desk.refused(&lead, tool, arguments).await, FOREIGN);
    }
    let mut named = proposal("k-3");
    named["workstream"] = next.workstream.clone();
    let words = desk.refused(&lead, PROPOSE, named).await;
    assert_eq!(words, "The arguments do not fit the schema of the tool.");

    desk.done(&lead, PROPOSE, proposal("k-1")).await;
    desk.done(&lead, SUMMARISE, json!({ "text": "Mine." }))
        .await;
    assert_eq!(desk.get(&next).await, before);
    let read = desk.read(&lead).await.to_string();
    assert!(!read.contains(foreign.as_str().unwrap()), "{read}");
    assert_eq!(desk.read(&next).await["name"], "Shop");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_014_a_thread_of_a_removed_device_is_unknown(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let removed = "UPDATE agent_threads.launches SET device_removed_at = now() \
        WHERE launch_id = $1";
    run(&pool, removed, lead.run).await;
    is_unknown(&desk, lead.thread, "a removed device").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_014_a_thread_that_did_not_start_is_unknown(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let evidence = "UPDATE agent_threads.launches SET evidence = $2 WHERE launch_id = $1";
    for word in ["refused", "failed", "stopped", "expired", "created"] {
        let said = sqlx::query(evidence).bind(lead.run).bind(word);
        said.execute(&pool).await.unwrap();
        if word == "created" {
            works(&desk, &lead).await;
        } else {
            is_unknown(&desk, lead.thread, word).await;
        }
    }
}
