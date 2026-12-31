//! Task TH234 (THR-296): the one record of each run on the hub runner, and its one end. The
//! results of a run on a node are in `nodes/results.rs`.

use std::{sync::Arc, time::Duration};

use anima_hub::fleet::bots::{
    runner::channel::RunnerState,
    runs::{Forge, Running, Starter},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::io::AsyncWriteExt as _;
use uuid::Uuid;

use super::{Facts, READY, STOP, Scene, at, replies::mention, started, waiting_bot};
use crate::hub::test_vault;

/// A row of `bots.runs`, as JSON.
pub(super) async fn records(pool: &PgPool, bot: &str) -> Vec<Value> {
    sqlx::query_scalar(
        "SELECT to_jsonb(r) FROM bots.runs r WHERE bot_id = $1::uuid ORDER BY started_at, run",
    )
    .bind(bot)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// The result and the reason of `record`; the end is there exactly when they are.
pub(super) fn end(record: &Value) -> (Value, Value) {
    assert_eq!(record["ended_at"].is_null(), record["result"].is_null());
    (record["result"].clone(), record["reason"].clone())
}

pub(super) fn ended(result: &str, reason: &str) -> (Value, Value) {
    (json!(result), json!(reason))
}

pub(super) const OPEN: (Value, Value) = (Value::Null, Value::Null);

/// The runner ends `run` with `outcome` and `cause`.
async fn ends(scene: &mut Scene, run: Uuid, outcome: &str, cause: Option<&str>) {
    let cleanup = json!({"home": "deleted", "workspace": "deleted", "signIn": "deleted"});
    let result = json!({"outcome": outcome, "cause": cause, "seconds": 3, "cleanup": cleanup});
    scene
        .send(&json!({"type": "ended", "run": run, "result": result}))
        .await;
}

/// The hub of `scene` after a restart: it follows no run.
pub(super) fn restarted(scene: &Scene, pool: &PgPool) -> Starter {
    Starter::new(Running {
        arrivals: anima_hub::fleet::agent_threads::Arrivals::default(),
        pool: pool.clone(),
        bus: scene.bots.hub.bus.clone(),
        link: scene.link.clone(),
        vault: test_vault(),
        forge: Arc::clone(&scene.github) as Arc<dyn Forge>,
        nodes: Arc::new(Facts(READY, Vec::new())),
        leads: Arc::new(super::nodes::NoLeads),
        clock: Arc::new(anima_hub::clock::FixedClock(crate::hub::start())),
        random: || Some([9; 16]),
    })
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th234_each_end_of_a_run_on_the_hub_has_its_result(pool: PgPool) {
    const UNKNOWN: &str = "ghp_a_word_of_the_runner";
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    let ends_as = [
        ("succeeded", None, ended("succeeded", "completed")),
        (
            "failed",
            Some("step_failed"),
            ended("failed", "step_failed"),
        ),
        ("failed", Some(UNKNOWN), ended("failed", "other_failure")),
        ("stopped", Some("timed_out"), ended("failed", "timed_out")),
        ("stopped", Some("update"), ended("lost", "update")),
        ("stopped", Some(UNKNOWN), ended("not_known", "unknown_stop")),
        (UNKNOWN, None, ended("not_known", "unknown_outcome")),
    ];
    for (minute, (outcome, cause, expected)) in (201..).zip(ends_as) {
        assert_eq!(scene.round(minute).await.started, 1, "{outcome}");
        let run = started(&mut scene).await.run;
        let open = records(&pool, &bot).await.pop().expect("a record");
        assert_eq!(open["run"], json!(run));
        assert_eq!(end(&open), OPEN);
        ends(&mut scene, run, outcome, cause).await;
        scene.settled(&bot).await;

        let record = records(&pool, &bot).await.pop().expect("a record");
        assert_eq!(end(&record), expected, "{outcome} {cause:?}");
        assert_eq!(
            (&record["run"], &record["thread"]),
            (&json!(run), &json!(run))
        );
        assert_eq!(record["device_id"], Value::Null, "the hub");
        let started_it: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM bots.triggers t JOIN bots.runs r ON r.trigger_id = t.id \
             WHERE r.run = $1 AND t.thread = $1 AND t.outcome = 'started')",
        )
        .bind(run)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(started_it, "the trigger of the run: {record}");
        assert!(!record.to_string().contains(UNKNOWN), "THR-280: {record}");
        mention(&pool, &bot, &format!("issue#{minute}")).await;
    }
    assert_eq!(records(&pool, &bot).await.len(), 7, "one for each run");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th234_a_stop_through_the_runner_ends_the_record_when_the_run_ended(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    assert_eq!(scene.round(201).await.started, 1);
    let run = started(&mut scene).await.run;

    let stop = scene.bots.post(STOP, json!({ "id": bot })).await;
    assert!(stop["errors"].is_null(), "{stop}");
    assert_eq!(end(&records(&pool, &bot).await[0]), OPEN, "it still runs");
    ends(&mut scene, run, "stopped", Some("bot_stopped")).await;
    scene.settled(&bot).await;

    let kept = records(&pool, &bot).await;
    assert_eq!(kept.len(), 1);
    assert_eq!(end(&kept[0]), ended("stopped", "bot_stopped"));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th234_a_stop_with_no_channel_to_the_runner_ends_the_record_at_once(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    assert_eq!(scene.round(201).await.started, 1);
    started(&mut scene).await;
    scene.runner.shutdown().await.expect("closed");
    for _ in 0..200 {
        if scene.link.view().state != RunnerState::Ready {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let stop = scene.bots.post(STOP, json!({ "id": bot })).await;
    assert_eq!(stop["data"]["stopBot"]["activeRun"], Value::Null, "{stop}");
    let kept = records(&pool, &bot).await;
    assert_eq!(kept.len(), 1);
    assert_eq!(end(&kept[0]), ended("stopped", "stopped_without_runner"));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th234_a_refused_start_and_its_next_run_are_two_records(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    assert_eq!(scene.round(201).await.started, 1);
    let first = started(&mut scene).await.run;
    let refused = json!({"type": "state", "run": first, "state": "refused", "cause": "slots_full"});
    scene.send(&refused).await;
    scene.settled(&bot).await;
    assert_eq!(
        scene.round(202).await.started,
        1,
        "the trigger waited again"
    );
    let second = started(&mut scene).await.run;
    ends(&mut scene, second, "succeeded", None).await;
    scene.settled(&bot).await;

    let kept = records(&pool, &bot).await;
    assert_eq!(kept.len(), 2, "{kept:?}");
    assert_eq!(end(&kept[0]), ended("refused", "slots_full"));
    assert_eq!(kept[0]["thread"], Value::Null, "no thread began");
    assert_eq!(end(&kept[1]), ended("succeeded", "completed"));
    assert_eq!(kept[0]["trigger_id"], kept[1]["trigger_id"]);

    sqlx::query("DELETE FROM bots.triggers")
        .execute(&pool)
        .await
        .unwrap();
    let kept = records(&pool, &bot).await;
    assert_eq!(kept.len(), 2, "a record outlives its trigger");
    assert_eq!(kept[0]["trigger_id"], Value::Null);
}

/// The hub stops after the claim: before the runner answered, or after the runner ended the run
/// and before the hub released it. The hub that starts again cannot tell them apart. Its rounds
/// race here, and the end that comes late changes nothing.
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th234_a_run_that_a_restarted_hub_does_not_follow_is_lost_once(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    assert_eq!(scene.round(201).await.started, 1);
    let run = started(&mut scene).await.run;

    let hubs = [(); 3].map(|()| restarted(&scene, &pool));
    let (one, two, three) = tokio::join!(
        hubs[0].round(at(202)),
        hubs[1].round(at(203)),
        hubs[2].round(at(204)),
    );
    let ends_seen: usize = [one, two, three]
        .into_iter()
        .map(|round| round.expect("a round").ended)
        .sum();
    assert_eq!(ends_seen, 1, "one release");
    let lost = records(&pool, &bot).await;
    assert_eq!(lost.len(), 1);
    assert_eq!(end(&lost[0]), ended("lost", "not_followed"));

    ends(&mut scene, run, "succeeded", None).await;
    super::replies::followed(&scene, 1).await;
    assert_eq!(records(&pool, &bot).await, lost, "one end");
}

/// An older release of the hub, after a roll back (ROL-070), clears the run and knows no record.
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th234_a_record_that_an_older_hub_left_open_does_not_hold_the_bot(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    assert_eq!(scene.round(201).await.started, 1);
    started(&mut scene).await;
    sqlx::query("UPDATE bots.bots SET active_run = NULL")
        .execute(&pool)
        .await
        .unwrap();
    mention(&pool, &bot, "issue#3").await;

    assert_eq!(scene.round(202).await.started, 1);
    let next = started(&mut scene).await.run;
    let kept = records(&pool, &bot).await;
    assert_eq!(kept.len(), 2, "{kept:?}");
    assert_eq!(end(&kept[0]), ended("not_known", "not_recorded"));
    assert_eq!((&kept[1]["run"], end(&kept[1])), (&json!(next), OPEN));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th234_a_followed_run_with_no_record_gets_one_and_then_its_true_end(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    assert_eq!(scene.round(201).await.started, 1);
    let run = started(&mut scene).await.run;
    let claimed = records(&pool, &bot).await;
    sqlx::query("DELETE FROM bots.runs")
        .execute(&pool)
        .await
        .unwrap();

    assert_eq!(scene.round(202).await.ended, 0);
    assert_eq!(records(&pool, &bot).await, claimed, "as the claim wrote it");
    ends(&mut scene, run, "succeeded", None).await;
    scene.settled(&bot).await;
    let kept = records(&pool, &bot).await;
    assert_eq!(kept.len(), 1);
    assert_eq!(end(&kept[0]), ended("succeeded", "completed"));
}
