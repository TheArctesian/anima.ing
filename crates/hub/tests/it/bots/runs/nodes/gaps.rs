//! Task TH234 (THR-296): the gaps that an older release of the hub leaves in the records (ROL-070),
//! and the rounds that close them while other transactions claim and release.

use std::time::Duration;

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{DEVICE, DONE, message, results::execute, state, turn_ended, working};
use crate::bots::runs::{
    at,
    records::{OPEN, end, ended, records, restarted},
    replies::mention,
};

/// What an older hub does at the end of a run: it knows no record.
const OLD_RELEASE: &str = "UPDATE bots.bots SET active_run = NULL, active_device_id = NULL";

/// Waits until a statement of this database waits for a lock.
async fn blocked(pool: &PgPool) {
    for _ in 0..500 {
        let waiting: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM pg_stat_activity \
             WHERE datname = current_database() AND wait_event_type = 'Lock')",
        )
        .fetch_one(pool)
        .await
        .unwrap();
        if waiting {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("nothing waited for the lock of the bot");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_a_record_left_open_ends_at_the_next_round_with_no_new_claim(pool: PgPool) {
    let (scene, _node, bot, _thread) = working(&pool).await;
    execute(
        &pool,
        "UPDATE bots.triggers SET outcome = 'refused', reason = 'edited' WHERE outcome = 'waiting'",
    )
    .await;
    execute(&pool, OLD_RELEASE).await;

    let round = scene.round(204).await;
    assert_eq!((round.ended, round.started), (0, 0), "{round:?}");
    let kept = records(&pool, &bot).await;
    assert_eq!(kept.len(), 1);
    assert_eq!(end(&kept[0]), ended("not_known", "not_recorded"));
    scene.round(205).await;
    assert_eq!(records(&pool, &bot).await, kept, "one end");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_an_active_run_with_no_record_gets_one_and_then_its_true_end(pool: PgPool) {
    let (scene, node, bot, mut thread) = working(&pool).await;
    let claimed = records(&pool, &bot).await;
    execute(&pool, "DELETE FROM bots.runs").await;

    assert_eq!(scene.round(204).await.ended, 0);
    assert_eq!(records(&pool, &bot).await, claimed, "as the claim wrote it");

    let said = [message(DONE), turn_ended("completed"), state("idle")];
    node.says(&mut thread, "idle", &said).await;
    assert_eq!(scene.round(205).await.ended, 1);
    let first = records(&pool, &bot).await.remove(0);
    assert_eq!(first["run"], json!(thread.launch));
    assert_eq!(end(&first), ended("succeeded", "completed"));
}

/// A claim that commits while a round waits for the lock: the round ends no fresh record.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_a_round_that_waits_for_a_claim_keeps_its_fresh_record(pool: PgPool) {
    let (scene, _node, bot, _thread) = working(&pool).await;
    execute(&pool, OLD_RELEASE).await;
    let fresh = uuid::Uuid::now_v7();
    let mut claim = pool.begin().await.unwrap();
    sqlx::raw_sql(&format!(
        "UPDATE bots.bots SET active_run = '{fresh}', active_device_id = '{DEVICE}'; \
         UPDATE bots.runs SET ended_at = started_at, result = 'not_known', reason = 'not_recorded'; \
         INSERT INTO bots.runs (run, bot_id, device_id, started_at) \
         VALUES ('{fresh}', '{bot}', '{DEVICE}', now())"
    ))
    .execute(&mut *claim)
    .await
    .unwrap();
    // The launch of the claim is not in this test, so the round then ends it as unknown: a fresh
    // record that the round closed wrongly would say `not_recorded`.
    let (round, ()) = tokio::join!(scene.starter.round(at(204)), async {
        blocked(&pool).await;
        claim.commit().await.unwrap();
    });
    assert_eq!(round.expect("no unique-index error").ended, 1);
    let ends: Vec<(Value, Value)> = records(&pool, &bot)
        .await
        .iter()
        .filter(|record| record["run"] == json!(fresh))
        .map(end)
        .collect();
    assert_eq!(ends, [ended("lost", "launch_unknown")]);
}

/// A release that commits while a round waits for the lock: the round opens no record for the run
/// that ended.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_a_round_that_waits_for_a_release_opens_no_record(pool: PgPool) {
    let (scene, _node, bot, _thread) = working(&pool).await;
    execute(
        &pool,
        "UPDATE bots.triggers SET outcome = 'refused', reason = 'edited' WHERE outcome = 'waiting'",
    )
    .await;
    execute(&pool, "DELETE FROM bots.runs").await;
    let mut release = pool.begin().await.unwrap();
    sqlx::raw_sql(OLD_RELEASE)
        .execute(&mut *release)
        .await
        .unwrap();
    let (round, ()) = tokio::join!(scene.starter.round(at(204)), async {
        blocked(&pool).await;
        release.commit().await.unwrap();
    });
    assert_eq!(round.expect("a round").started, 0);
    assert_eq!(records(&pool, &bot).await, Vec::<Value>::new());
}

/// Four hubs run their rounds at the same time, again and again after an older hub cleared the run:
/// one claims, each reconciles, none fails, and the record of the active run stays open.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_racing_claims_and_rounds_keep_one_open_record(pool: PgPool) {
    let (scene, _node, bot, _thread) = working(&pool).await;
    let hubs = [(); 4].map(|()| restarted(&scene, &pool));
    for minute in 204..212 {
        execute(&pool, OLD_RELEASE).await;
        mention(&pool, &bot, &format!("issue#{minute}")).await;
        let rounds = tokio::join!(
            hubs[0].round(at(minute)),
            hubs[1].round(at(minute)),
            hubs[2].round(at(minute)),
            hubs[3].round(at(minute)),
        );
        let started: usize = [rounds.0, rounds.1, rounds.2, rounds.3]
            .into_iter()
            .map(|round| round.expect("no round fails").started)
            .sum();
        assert_eq!(started, 1, "minute {minute}");
        let active = scene.active_run(&bot).await;
        let kept = records(&pool, &bot).await;
        let (open, closed): (Vec<Value>, Vec<Value>) = kept
            .into_iter()
            .partition(|record| record["ended_at"].is_null());
        assert_eq!(open.len(), 1, "{open:?}");
        assert_eq!((&open[0]["run"], end(&open[0])), (&active, OPEN));
        assert_eq!(closed.len(), usize::try_from(minute - 203).unwrap());
        for record in &closed {
            assert_eq!(end(record), ended("not_known", "not_recorded"));
        }
    }
}
