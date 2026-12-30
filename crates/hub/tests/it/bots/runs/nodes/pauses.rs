//! Task TH235: a bot pauses after five runs in a row that failed or were lost (THR-297), and the end of
//! the program that the node names decides the result of a run whose turn did not end (THR-296).

use proptest::{prelude::*, strategy::ValueTree as _, test_runner::TestRunner};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Scene, results::execute, state, working};
use crate::bots::{
    DEVICE,
    runs::records::{end, ended, records},
    schedule::{
        READY,
        pauses::{channel, notices, paused},
        ticking,
    },
};

const RESUME: &str = "mutation($id: ID!) { resumeBot(id: $id) { state pauseCause } }";

/// Ended runs of `bot` with these results, one for each minute before the hub started, in order.
async fn ran(pool: &PgPool, bot: &str, results: &[&str]) {
    for (index, result) in results.iter().enumerate() {
        let before = i32::try_from(results.len() - index).unwrap();
        sqlx::query(
            "INSERT INTO bots.runs (run, bot_id, started_at, ended_at, result, reason) \
             SELECT gen_random_uuid(), $1::uuid, at, at, $3, 'other_failure' \
             FROM (SELECT $4::timestamptz - make_interval(mins => $2) AS at) AS time",
        )
        .bind(bot)
        .bind(before)
        .bind(result)
        .bind(super::at(0))
        .execute(pool)
        .await
        .unwrap();
    }
}

fn stopped(end: &str) -> Value {
    json!({"change": "state", "state": "stopped", "end": end})
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_297_the_fifth_failure_pauses_the_bot_and_a_resume_counts_from_zero(pool: PgPool) {
    let (scene, node, bot, mut thread) = working(&pool).await;
    channel(&pool).await;
    ran(
        &pool,
        &bot,
        &["failed", "lost", "stopped", "failed", "not_known", "failed"],
    )
    .await;
    node.says(&mut thread, "stopped", &[stopped("error")]).await;
    let round = scene.round(204).await;
    assert_eq!((round.ended, round.started), (1, 0), "the next time waits");

    let last = records(&pool, &bot).await.pop().expect("a record");
    assert_eq!(end(&last), ended("failed", "program_failed"));
    let by_the_hub = ["PAUSED", "FAILURES", "PROGRAM_FAILED"].map(Value::from);
    assert_eq!(paused(&scene.bots, &bot).await, by_the_hub);
    let told = notices(&pool, "bot_paused").await;
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0]["body"].as_str().unwrap().contains("program failed"));
    let causes: Vec<Value> = sqlx::query_scalar(
        "SELECT change -> 'cause' FROM events.audit_log WHERE change ->> 'action' = 'bot.pause'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(causes, [json!("failures")]);

    let resumed = scene.bots.post(RESUME, json!({ "id": bot })).await;
    assert_eq!(
        resumed["data"]["resumeBot"]["pauseCause"],
        Value::Null,
        "{resumed}"
    );
    lost(&scene, &pool, &bot).await;
    assert_ne!(paused(&scene.bots, &bot).await[0], "PAUSED", "two failures");
}

/// The runs can pause a bot before the first round of the schedule after an outage reads its times.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_298_the_times_before_the_fifth_failure_are_missed_and_not_skipped(pool: PgPool) {
    let (scene, node, bot, mut thread) = working(&pool).await;
    ran(&pool, &bot, &["failed"; 4]).await;
    node.says(&mut thread, "stopped", &[stopped("error")]).await;
    scene.round(204).await;
    assert_eq!(paused(&scene.bots, &bot).await[1], "FAILURES");
    execute(&pool, "DELETE FROM bots.triggers").await;
    let ticking = ticking(&pool, &scene.bots, READY);
    let tick = ticking.round(super::at(210)).await.expect("a round");
    assert_eq!((tick.times, tick.missed), (0, 3), "13:00, 14:00 and 15:00");
}

/// Ends a run of `bot` whose launch the hub does not know, which is Lost.
async fn lost(scene: &Scene, pool: &PgPool, bot: &str) {
    let run = uuid::Uuid::now_v7();
    execute(
        pool,
        &format!(
            "DELETE FROM bots.triggers; DELETE FROM bots.runs WHERE ended_at IS NULL; \
             UPDATE bots.bots SET active_run = '{run}', active_device_id = '{DEVICE}'; \
             INSERT INTO bots.runs (run, bot_id, device_id, started_at) \
             VALUES ('{run}', '{bot}', '{DEVICE}', '2030-05-05T12:00:00Z')"
        ),
    )
    .await;
    assert_eq!(scene.round(210).await.ended, 1);
}

/// Whatever the runs before were, the hub pauses the bot exactly when the runs that failed or were lost
/// after the last one that succeeded are five.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_297_only_failed_and_lost_runs_count(pool: PgPool) {
    let (scene, _node, bot, _thread) = working(&pool).await;
    let result = prop::sample::select(vec![
        "failed",
        "failed",
        "failed",
        "lost",
        "lost",
        "lost",
        "succeeded",
        "stopped",
        "refused",
        "not_known",
    ]);
    let results = prop::collection::vec(result, 0..12);
    let mut runner = TestRunner::deterministic();
    let mut pauses = 0;
    for _ in 0..60 {
        let before = results.new_tree(&mut runner).unwrap().current();
        execute(
            &pool,
            "DELETE FROM bots.runs; UPDATE bots.bots SET paused = false, active_run = NULL, \
             active_device_id = NULL",
        )
        .await;
        ran(&pool, &bot, &before).await;
        lost(&scene, &pool, &bot).await;
        let after = before.rsplit(|one| *one == "succeeded").next().unwrap();
        let bad = after
            .iter()
            .filter(|one| matches!(**one, "failed" | "lost"));
        let expected = bad.count() + 1 >= 5;
        let found = paused(&scene.bots, &bot).await[0] == "PAUSED";
        assert_eq!(found, expected, "{before:?}");
        pauses += usize::from(found);
    }
    assert!((5..55).contains(&pauses), "both ends are tried: {pauses}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_296_a_person_at_the_computer_who_ended_the_program_stopped_the_run(pool: PgPool) {
    let (scene, node, bot, mut thread) = working(&pool).await;
    // An end of before the last start of the program says nothing of this end.
    let said = [stopped("error"), state("working"), stopped("asked")];
    node.says(&mut thread, "stopped", &said).await;
    assert_eq!(scene.round(204).await.ended, 1);
    let record = records(&pool, &bot).await.remove(0);
    assert_eq!(end(&record), ended("stopped", "thread_ended"));
}
