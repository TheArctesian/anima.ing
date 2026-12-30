//! The lead starts the agent of a piece (WKS-051 to WKS-053).

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use anima_hub::{
    clock::Clock as _,
    ids::RepositoryId,
    work::workstreams::{
        lead::{
            pulls::{Pulls, Unread},
            waking::Waking,
        },
        model::Seen,
    },
};
use uuid::Uuid;

use super::{Desk, Lead, PVE_01, START, input};
use crate::workstreams::full_auto;

struct NoPulls;

#[async_trait::async_trait]
impl Pulls for NoPulls {
    async fn now(&self, _: RepositoryId, _: i32) -> Result<Option<Seen>, Unread> {
        Err(Unread)
    }
}

async fn started(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM workstreams.piece_starts")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn launches(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM agent_threads.launches")
        .fetch_one(pool)
        .await
        .unwrap()
}

fn start(key: &str, piece: &Value) -> Value {
    json!({ "key": key, "piece": piece })
}

/// A lead whose workstream has one piece that the person accepted.
async fn with_piece(desk: &Desk, level: &str) -> (Lead, Value) {
    let mut wanted = full_auto("Billing");
    wanted["level"] = json!(level);
    let lead = desk.leading("lead", wanted).await;
    let piece = desk
        .streams
        .piece(&lead.workstream, "Move the numbers")
        .await;
    (lead, piece)
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_053_an_agent_starts_one_time_on_a_computer_with_no_tools_of_the_lead(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let (lead, piece) = with_piece(&desk, "WORK").await;
    let before = launches(&pool).await;

    let said = desk.done(&lead, START, start("s-1", &piece)).await;
    let again = desk.done(&lead, START, start("s-1", &piece)).await;

    assert_eq!(said, again, "a repeat gives the same answer");
    assert_eq!(launches(&pool).await, before + 1);
    let busy = desk.refused(&lead, START, start("s-2", &piece)).await;
    assert!(busy.contains("works on this piece"), "{busy}");
    let (launch, access, unattended): (Uuid, String, bool) = sqlx::query_as(
        "SELECT launch_id, access, unattended FROM agent_threads.launches WHERE launch_id = \
         (SELECT launch FROM workstreams.piece_starts)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((access.as_str(), unattended), ("full_access", true));
    let leads: i64 =
        sqlx::query_scalar("SELECT count(*) FROM workstreams.lead_runs WHERE run = $1")
            .bind(launch)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(leads, 0, "the agent of a piece leads nothing");
    let actions = desk.streams.actions().await;
    assert!(
        format!("{actions:?}").contains("workstream.piece.start"),
        "{actions:?}"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_052_with_no_computer_for_the_need_nothing_starts(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let (lead, piece) = with_piece(&desk, "FULL_AUTO").await;
    let before = launches(&pool).await;
    let mut wanted = start("s-1", &piece);
    wanted["needs"] = json!("macos");

    let said = desk.refused(&lead, START, wanted.clone()).await;

    assert!(said.contains("No computer"), "{said}");
    assert_eq!((started(&pool).await, launches(&pool).await), (0, before));
    wanted["needs"] = json!("linux");
    desk.done(&lead, START, wanted).await;
    for (name, word) in [
        ("needs", "pve-01"),
        ("device", "x"),
        ("folder", "/etc"),
        ("access", "x"),
    ] {
        let mut other = start("s-3", &piece);
        other[name] = json!(word);
        let said = desk.refused(&lead, START, other).await;
        assert!(said.contains("do not fit the schema"), "{name}: {said}");
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_051_a_lead_that_only_proposes_and_a_foreign_piece_start_nothing(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let (lead, piece) = with_piece(&desk, "PROPOSE").await;
    let other = desk.streams.made(input("Other")).await["id"].clone();
    let foreign = desk.streams.piece(&other, "Not yours").await;
    for piece in [&piece, &foreign] {
        let (status, said) = desk.calls(&lead, START, start("s-1", piece)).await;
        assert_eq!(
            (status, &said["refused"]),
            (StatusCode::OK, &json!(true)),
            "{said}"
        );
    }
    assert_eq!(started(&pool).await, 0);
}

impl Desk {
    /// The one start of a piece that has no end yet.
    async fn waiting(&self) -> Uuid {
        sqlx::query_scalar("SELECT launch FROM workstreams.piece_starts WHERE ended IS NULL")
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    /// The computer takes `launch` and says what became of it; its thread, when it made one.
    async fn answers(&self, launch: Uuid, outcome: &str) -> Option<String> {
        let runner = self.dispatched(launch).await;
        let made = outcome == "created";
        let mut thread = None;
        if made {
            let now = self
                .hub
                .clock
                .now()
                .to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
            let summary = json!({"runnerId": runner, "program": "codex", "state": "working",
                "title": "piece", "startedAt": now, "activityAt": now, "revision": 1});
            let entry = json!({"sequence": 1, "content": {"change": "state", "state": "working"}});
            let body = json!({"device": PVE_01, "summary": summary, "entries": [entry]});
            let (status, kept) = self.post("/daemon/v1/threads/entries", body).await;
            assert_eq!(status, StatusCode::OK, "{kept}");
            thread = Some(kept["id"].as_str().unwrap().to_owned());
        }
        let work: Uuid =
            sqlx::query_scalar("SELECT work_id FROM agent_threads.launches WHERE launch_id = $1")
                .bind(launch)
                .fetch_one(&self.pool)
                .await
                .unwrap();
        let evidence = json!({"device": PVE_01, "launch": launch, "work": work, "attempt": 1,
            "outcome": outcome, "thread": made.then_some(runner),
            "cause": (!made).then_some("failed")});
        let (status, kept) = self.post("/work/v1/thread-launch-evidence", evidence).await;
        assert_eq!(status, StatusCode::OK, "{kept}");
        thread
    }

    async fn round(&self) {
        let waking = Waking {
            db: self.pool.clone(),
            bus: anima_hub::fleet::events::Bus::new(8),
            clock: self.hub.clock.clone(),
        };
        waking.round(&NoPulls, self.hub.clock.now()).await.unwrap();
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_053_the_thread_of_a_start_is_linked_to_its_piece(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let (lead, piece) = with_piece(&desk, "WORK").await;
    desk.done(&lead, START, start("s-1", &piece)).await;
    let thread = desk.answers(desk.waiting().await, "created").await;
    desk.round().await;
    let linked: Vec<Uuid> = sqlx::query_scalar("SELECT thread_id FROM workstreams.piece_threads")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(linked, [thread.unwrap().parse::<Uuid>().unwrap()]);
    let busy = desk.refused(&lead, START, start("s-2", &piece)).await;
    assert!(busy.contains("works on this piece"), "{busy}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_051_a_start_that_failed_can_start_again_three_times_at_most(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let (lead, piece) = with_piece(&desk, "WORK").await;
    for key in ["s-1", "s-2", "s-3"] {
        desk.done(&lead, START, start(key, &piece)).await;
        desk.answers(desk.waiting().await, "not_created").await;
        desk.round().await;
    }
    let before = launches(&pool).await;
    let no = desk.refused(&lead, START, start("s-4", &piece)).await;
    assert!(no.contains("3 times"), "{no}");
    assert_eq!(launches(&pool).await, before);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_051_the_person_can_stop_an_agent_that_no_computer_claimed(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let (lead, _) = with_piece(&desk, "WORK").await;
    let change = async |sql: &'static str| sqlx::query(sql).execute(&pool).await.unwrap();
    for (key, takes_back, gives_again) in [
        (
            "s-1",
            "UPDATE workstreams.workstreams SET state = 'paused'",
            "UPDATE workstreams.workstreams SET state = 'active'",
        ),
        (
            "s-2",
            "UPDATE workstreams.workstreams SET level = 'propose'",
            "UPDATE workstreams.workstreams SET level = 'work'",
        ),
        (
            "s-3",
            "UPDATE workstreams.pieces SET standing = 'dropped'",
            "UPDATE workstreams.pieces SET standing = 'accepted'",
        ),
        ("s-4", "DELETE FROM workstreams.workstreams", "SELECT 1"),
    ] {
        let piece = desk.streams.piece(&lead.workstream, key).await;
        desk.done(&lead, START, start(key, &piece)).await;
        change(takes_back).await;
        let (status, item) = desk.claim().await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{takes_back}: {item}");
        change(gives_again).await;
        let (status, item) = desk.claim().await;
        assert_eq!(
            status,
            StatusCode::NO_CONTENT,
            "it never starts later: {item}"
        );
        desk.round().await;
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_051_a_paused_bot_starts_no_agent_in_its_last_run(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let (lead, piece) = with_piece(&desk, "WORK").await;
    sqlx::query("UPDATE bots.bots SET paused = true")
        .execute(&pool)
        .await
        .unwrap();
    let no = desk.refused(&lead, START, start("s-1", &piece)).await;
    assert!(no.contains("paused"), "{no}");
    assert_eq!(started(&pool).await, 0);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_053_a_thread_with_no_prompt_yet_is_not_an_agent_that_stopped(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let (lead, piece) = with_piece(&desk, "WORK").await;
    desk.done(&lead, START, start("s-1", &piece)).await;
    desk.answers(desk.waiting().await, "created").await;
    sqlx::query("UPDATE agent_threads.summaries SET state = 'idle' WHERE title = 'piece'")
        .execute(&pool)
        .await
        .unwrap();
    desk.round().await;
    let busy = desk.refused(&lead, START, start("s-2", &piece)).await;
    assert!(busy.contains("works on this piece"), "{busy}");
}
