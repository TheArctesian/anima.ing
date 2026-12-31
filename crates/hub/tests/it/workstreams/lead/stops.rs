//! Stop everything for the agents of the pieces (WKS-054, WKS-057).

use std::time::Duration;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::{Connection as _, PgConnection, PgPool};

use super::{Desk, READ, START};
use crate::workstreams::full_auto;

const STOP: &str = "mutation($id: ID!) { stopWorkstream(id: $id) { workstream { state } \
    stoppedThreadIds waitingThreadIds notStoppedThreadIds } }";

async fn stopped(desk: &Desk, workstream: &Value) -> Value {
    let stop = desk.streams.post(STOP, json!({ "id": workstream })).await;
    assert!(stop["errors"].is_null(), "{stop}");
    stop["data"]["stopWorkstream"].clone()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_054_the_agent_of_a_piece_that_waits_never_starts(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.leading("lead", full_auto("Billing")).await;
    let piece = desk
        .streams
        .piece(&lead.workstream, "Move the numbers")
        .await;
    desk.done(&lead, START, json!({ "key": "s-1", "piece": piece }))
        .await;

    let stop = stopped(&desk, &lead.workstream).await;

    assert_eq!(stop["workstream"]["state"], "PAUSED");
    sqlx::query("UPDATE workstreams.workstreams SET state = 'active'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(desk.claim().await.0, StatusCode::NO_CONTENT);
}

/// The hub wrote the start and the computer does not see it yet: it never starts, also when the person
/// makes the workstream active again at once.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_054_a_start_that_is_not_queued_yet_is_given_up(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.leading("lead", full_auto("Billing")).await;
    let piece = desk
        .streams
        .piece(&lead.workstream, "Move the numbers")
        .await;
    sqlx::query(
        "INSERT INTO workstreams.piece_starts (launch, piece_id, started_at) \
         VALUES (gen_random_uuid(), $1::uuid, now())",
    )
    .bind(piece.as_str())
    .execute(&pool)
    .await
    .unwrap();

    stopped(&desk, &lead.workstream).await;

    let ended: Option<String> = sqlx::query_scalar("SELECT ended FROM workstreams.piece_starts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(ended.as_deref(), Some("failed"));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_057_a_thread_of_the_desk_is_named_and_not_stopped(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.leading("lead", full_auto("Billing")).await;
    let piece = desk
        .streams
        .piece(&lead.workstream, "Move the numbers")
        .await;
    let works = desk.streams.thread("working").await;
    let rests = desk.streams.thread("idle").await;
    for thread in [works, rests] {
        desk.streams
            .link(&piece, json!({ "threadId": thread }))
            .await;
    }

    let stop = stopped(&desk, &lead.workstream).await;

    assert_eq!(stop["notStoppedThreadIds"], json!([works]));
    let actions = desk.streams.actions().await;
    assert!(
        format!("{actions:?}").contains("workstream.stop"),
        "{actions:?}"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_054_a_finished_workstream_stays_finished(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.leading("lead", full_auto("Billing")).await;
    sqlx::query("UPDATE workstreams.workstreams SET state = 'finished'")
        .execute(&pool)
        .await
        .unwrap();
    let stop = stopped(&desk, &lead.workstream).await;
    assert_eq!(stop["workstream"]["state"], "FINISHED");
}

/// WKS-056: the program of the lead can live until its computer obeys. It can do nothing in that time,
/// also when the person makes the workstream active again.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_056_a_stopped_lead_has_no_tools(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.leading("lead", full_auto("Billing")).await;
    assert_eq!(desk.calls(&lead, READ, json!({})).await.0, StatusCode::OK);

    stopped(&desk, &lead.workstream).await;
    sqlx::query("UPDATE workstreams.workstreams SET state = 'active'")
        .execute(&pool)
        .await
        .unwrap();

    let (status, said) = desk.calls(&lead, READ, json!({})).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
}

/// The stop comes while the start of an agent is on its way to the computer: it waits, sees the launch and
/// refuses it.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_054_a_stop_during_a_start_sees_the_launch(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.leading("lead", full_auto("Billing")).await;
    let piece = desk
        .streams
        .piece(&lead.workstream, "Move the numbers")
        .await;
    // Each launch names this row, so the start stops half way.
    let mut held = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM agent_threads.fingerprint_keys FOR UPDATE")
        .execute(&mut *held)
        .await
        .unwrap();
    // Its own connection: the start, the stop and the held row can use all that a test has.
    let blocked = async |on: &'static str| {
        let waits = "SELECT EXISTS (SELECT FROM pg_stat_activity WHERE datname = current_database() \
             AND wait_event_type = 'Lock' AND query LIKE '%' || $1 || '%')";
        let mut own = PgConnection::connect_with(&pool.connect_options())
            .await
            .unwrap();
        while !sqlx::query_scalar::<_, bool>(waits)
            .bind(on)
            .fetch_one(&mut own)
            .await
            .unwrap()
        {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        own.close().await.unwrap();
    };
    let start = desk.done(&lead, START, json!({ "key": "s-1", "piece": piece }));
    let stop = async {
        blocked("INSERT INTO agent_threads.launches").await;
        stopped(&desk, &lead.workstream).await;
    };
    let release = async {
        blocked("FROM workstreams.workstreams").await;
        held.rollback().await.unwrap();
    };
    let all = async { tokio::join!(start, stop, release) };
    tokio::time::timeout(Duration::from_secs(20), all)
        .await
        .expect("the stop waits for the start");

    let evidence: Option<String> = sqlx::query_scalar(
        "SELECT evidence FROM agent_threads.launches WHERE launch_id = \
         (SELECT launch FROM workstreams.piece_starts)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(evidence.as_deref(), Some("refused"));
}

/// A start that the person stopped is no failure of its piece: the lead can start it as often as before.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_054_a_stopped_start_does_not_count_against_its_piece(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.leading("lead", full_auto("Billing")).await;
    let piece = desk
        .streams
        .piece(&lead.workstream, "Move the numbers")
        .await;
    sqlx::query(
        "INSERT INTO workstreams.piece_starts (launch, piece_id, started_at) \
         SELECT gen_random_uuid(), $1::uuid, now() FROM generate_series(1, 3)",
    )
    .bind(piece.as_str())
    .execute(&pool)
    .await
    .unwrap();
    stopped(&desk, &lead.workstream).await;
    // The person resumes, and a new run leads: the old one is stopped for good.
    sqlx::query("UPDATE workstreams.workstreams SET state = 'active'")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE agent_threads.launches SET stop_asked_at = NULL")
        .execute(&pool)
        .await
        .unwrap();

    desk.done(&lead, START, json!({ "key": "s-1", "piece": piece }))
        .await;
}
