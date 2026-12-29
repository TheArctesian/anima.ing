//! Task TH234 (THR-296): the result of a run on a node, from the last turn of its thread, and the
//! record of a run that was active when migration 1110 made the table.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{DEVICE, DONE, Node, Scene, mentioned, message, state, turn_ended, working};
use crate::{
    bots::runs::records::{end, ended, records},
    daemon::{batches::time, harness::Daemons, harness::pushing_now},
};

const MIGRATION: &str = include_str!("../../../../../migrations/1110_bots_runs.sql");

pub(super) async fn execute(pool: &PgPool, sql: &str) {
    sqlx::raw_sql(sql).execute(pool).await.expect(sql);
}

/// The first record of `bot` after the round at `minute` ended its run.
async fn settled(scene: &Scene, pool: &PgPool, bot: &str, minute: i64) -> Value {
    assert_eq!(scene.round(minute).await.ended, 1);
    records(pool, bot).await.remove(0)
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_a_completed_turn_succeeded_and_the_record_names_the_node_and_its_thread(
    pool: PgPool,
) {
    let (scene, node, bot, mut thread) = working(&pool).await;
    let open = records(&pool, &bot).await;
    assert_eq!(open.len(), 1);
    assert_eq!(end(&open[0]), (Value::Null, Value::Null));

    let said = [message(DONE), turn_ended("completed"), state("idle")];
    node.says(&mut thread, "idle", &said).await;
    let record = settled(&scene, &pool, &bot, 204).await;

    assert_eq!(end(&record), ended("succeeded", "completed"));
    assert_eq!(record["run"], json!(thread.launch));
    assert_eq!(record["thread"], json!(thread.id));
    assert_eq!(record["device_id"], json!(DEVICE));
    assert!(!record.to_string().contains(DONE), "THR-280");
    scene.round(205).await;
    assert_eq!(records(&pool, &bot).await[0], record, "one end");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_a_failed_turn_failed(pool: PgPool) {
    let (scene, node, bot, mut thread) = working(&pool).await;
    let said = [turn_ended("failed"), state("idle")];
    node.says(&mut thread, "idle", &said).await;
    let record = settled(&scene, &pool, &bot, 204).await;
    assert_eq!(end(&record), ended("failed", "turn_failed"));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_a_run_that_the_person_ended_in_its_turn_is_stopped(pool: PgPool) {
    let (scene, node, bot, thread) = working(&pool).await;
    node.ended_by_the_person(&thread).await;
    let record = settled(&scene, &pool, &bot, 204).await;
    assert_eq!(end(&record), ended("stopped", "thread_ended"));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_an_interruption_with_no_command_of_a_person_is_not_known(pool: PgPool) {
    let (scene, node, bot, mut thread) = working(&pool).await;
    let said = [turn_ended("interrupted"), state("idle")];
    node.says(&mut thread, "idle", &said).await;
    let record = settled(&scene, &pool, &bot, 204).await;
    assert_eq!(end(&record), ended("not_known", "interrupted"));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_a_program_that_ended_in_its_turn_is_not_known(pool: PgPool) {
    let (scene, node, bot, mut thread) = working(&pool).await;
    node.says(&mut thread, "stopped", &[state("stopped")]).await;
    let record = settled(&scene, &pool, &bot, 204).await;
    assert_eq!(end(&record), ended("not_known", "turn_not_ended"));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_a_thread_that_is_no_longer_shared_is_not_known(pool: PgPool) {
    let (scene, _node, bot, _thread) = working(&pool).await;
    execute(&pool, "UPDATE agent_threads.launches SET withdrawn = true").await;
    let record = settled(&scene, &pool, &bot, 204).await;
    assert_eq!(end(&record), ended("not_known", "not_shared"));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_a_run_whose_node_left_the_hub_is_lost(pool: PgPool) {
    let (scene, _node, bot, _thread) = working(&pool).await;
    execute(
        &pool,
        &format!("DELETE FROM devices.devices WHERE id = '{DEVICE}'"),
    )
    .await;
    let record = settled(&scene, &pool, &bot, 204).await;
    assert_eq!(end(&record), ended("lost", "node_unavailable"));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_a_run_whose_launch_the_hub_does_not_know_is_lost(pool: PgPool) {
    let (scene, _node, bot, _thread) = working(&pool).await;
    let unknown = uuid::Uuid::now_v7();
    execute(
        &pool,
        &format!(
            "UPDATE bots.bots SET active_run = '{unknown}'; UPDATE bots.runs SET run = '{unknown}'"
        ),
    )
    .await;
    let record = settled(&scene, &pool, &bot, 204).await;
    assert_eq!(end(&record), ended("lost", "launch_unknown"));
}

/// A launch that the hub cannot queue keeps no record of its claim; one that the node refuses ends
/// as refused.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_a_start_that_was_not_queued_has_no_record_and_a_refused_one_is_refused(
    pool: PgPool,
) {
    let hub = Daemons::at(&pool, pushing_now(&pool).await).await;
    let scene = Scene::new(&pool).await;
    let node = Node::on(hub).await;
    let bot = mentioned(&scene, &pool).await;
    execute(&pool, "UPDATE agent_threads.start_offers SET pairs = '[]'").await;
    assert_eq!(scene.round(201).await.started, 0, "no offer");
    assert_eq!(records(&pool, &bot).await, Vec::<Value>::new());

    assert_eq!(
        node.claim().await.0,
        StatusCode::NO_CONTENT,
        "it offers again"
    );
    assert_eq!(scene.round(202).await.started, 1);
    let launch = scene.active_run(&bot).await;
    let (status, work) = node.claim().await;
    assert_eq!(status, StatusCode::OK, "{work}");
    let refused = json!({"device": DEVICE, "launch": launch, "work": work["id"], "attempt": 1,
        "outcome": "not_created", "thread": null, "cause": "refused"});
    let (status, kept) = node.post("/work/v1/thread-launch-evidence", refused).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    let record = settled(&scene, &pool, &bot, 203).await;
    assert_eq!(end(&record), ended("refused", "node_refused"));
    assert_eq!(record["thread"], Value::Null);
}

/// Migration 1110 on a hub with active runs: one on a node whose thread is bound, one on the hub,
/// and one with nothing that names its trigger or its start.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th234_the_migration_opens_a_record_for_each_run_that_is_active(pool: PgPool) {
    let (scene, node, bot, mut thread) = working(&pool).await;
    let before = records(&pool, &bot).await;
    let on_hub = scene.bots.make("on-hub", "Go.").await["id"].clone();
    let bare = scene.bots.make("bare", "Go.").await["id"].clone();
    let (on_hub, bare) = (on_hub.as_str().unwrap(), bare.as_str().unwrap());
    let run = uuid::Uuid::now_v7();
    let started = time(crate::hub::start());
    execute(
        &pool,
        &format!(
            "DROP TABLE bots.runs; \
             UPDATE bots.bots SET active_run = '{run}' WHERE id = '{on_hub}'; \
             UPDATE bots.bots SET active_run = gen_random_uuid() WHERE id = '{bare}'; \
             INSERT INTO bots.triggers (id, bot_id, kind, reference, at, outcome, thread) \
             VALUES ('{run}', '{on_hub}', 'manual', 'now', '{started}', 'started', '{run}')"
        ),
    )
    .await;

    execute(&pool, MIGRATION).await;

    assert_eq!(records(&pool, &bot).await, before, "as the claim wrote it");
    let hub_record = records(&pool, on_hub).await.remove(0);
    let of_run = json!(run);
    assert_eq!(
        (
            &hub_record["trigger_id"],
            &hub_record["thread"],
            &hub_record["device_id"]
        ),
        (&of_run, &of_run, &Value::Null)
    );
    let at_trigger: bool = sqlx::query_scalar(
        "SELECT r.started_at = t.at FROM bots.runs r JOIN bots.triggers t ON t.id = r.trigger_id \
         WHERE r.run = $1",
    )
    .bind(run)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(at_trigger, "no machine run: the time of the trigger");
    let bare_record = records(&pool, bare).await.remove(0);
    assert_eq!(bare_record["trigger_id"], Value::Null, "{bare_record}");

    let said = [message(DONE), turn_ended("completed"), state("idle")];
    node.says(&mut thread, "idle", &said).await;
    assert_eq!(scene.round(204).await.ended, 3);
    assert_eq!(
        end(&records(&pool, &bot).await[0]),
        ended("succeeded", "completed")
    );
    for lost in [on_hub, bare] {
        let record = records(&pool, lost).await.remove(0);
        assert_eq!(end(&record), ended("lost", "not_followed"));
    }
}
