//! The ends of a run on a node: its turn, a turn that failed, its program, the person, and none
//! while a question to the person is open (THR-265, THR-270).

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{DONE, NEXT_RUNNER, message, prompt, state, tick, turn_ended, turn_started, working};
use crate::bots::runs::triggers;

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_265_a_run_on_a_node_ends_with_its_turn_and_the_next_time_starts(pool: PgPool) {
    let (scene, node, bot, mut thread) = working(&pool).await;

    let end = [message(DONE), turn_ended("completed"), state("idle")];
    node.says(&mut thread, "idle", &end).await;
    let round = scene.round(204).await;

    assert_eq!(round.ended, 1, "nobody stopped it, and it ended: {round:?}");
    assert_eq!(round.started, 1, "the time of the schedule that waited");
    let replies = scene.github.replies();
    assert_eq!(replies, [(3, DONE.to_owned())], "the mention has its reply");
    let next = scene.active_run(&bot).await;
    assert_ne!(next, json!(thread.launch), "a new run");
    let mut second = node.takes(next.as_str().expect("a run"), NEXT_RUNNER).await;
    let turn = [prompt(), message("Again."), turn_ended("completed")];
    node.says(&mut second, "idle", &turn).await;
    assert_eq!(scene.round(205).await.ended, 1, "and it ends too");
    assert!(scene.active_run(&bot).await.is_null());

    tick(&scene, &pool, 245).await;
    assert_eq!(scene.round(246).await.started, 1, "the next time starts");
    assert_eq!(scene.github.replies().len(), 1, "a time takes no reply");
    let outcomes: Vec<Value> = triggers(&scene.bots, &bot)
        .await
        .iter()
        .map(|trigger| trigger["outcome"].clone())
        .collect();
    assert_eq!(outcomes, ["STARTED", "STARTED", "STARTED"]);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_270_a_run_on_a_node_that_failed_ends_and_posts_nothing(pool: PgPool) {
    let (scene, node, bot, mut thread) = working(&pool).await;

    let end = [message("Half way."), turn_ended("failed"), state("idle")];
    node.says(&mut thread, "idle", &end).await;

    assert_eq!(scene.round(204).await.ended, 1);
    assert_ne!(scene.active_run(&bot).await, json!(thread.launch));
    assert_eq!(scene.github.replies(), Vec::new(), "a failed turn");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_270_a_run_whose_program_ended_in_its_turn_ends_and_posts_nothing(pool: PgPool) {
    let (scene, node, bot, mut thread) = working(&pool).await;

    let end = [message("Half way."), state("stopped")];
    node.says(&mut thread, "stopped", &end).await;

    assert_eq!(scene.round(204).await.ended, 1);
    assert_ne!(scene.active_run(&bot).await, json!(thread.launch));
    assert_eq!(scene.github.replies(), Vec::new(), "no turn ended");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_270_a_finished_run_that_the_person_ends_posts_its_reply_once(pool: PgPool) {
    let (scene, node, bot, mut thread) = working(&pool).await;

    let end = [message(DONE), turn_ended("completed"), state("idle")];
    node.says(&mut thread, "idle", &end).await;
    node.ended_by_the_person(&thread).await;

    assert_eq!(scene.round(204).await.ended, 1);
    assert_ne!(scene.active_run(&bot).await, json!(thread.launch));
    assert_eq!(scene.github.replies(), [(3, DONE.to_owned())]);
    let shown = triggers(&scene.bots, &bot).await;
    assert_eq!(shown[0]["reference"], "issue#3", "{shown:?}");
    scene.round(205).await;
    assert_eq!(scene.github.replies().len(), 1, "one run, one comment");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_270_a_run_that_the_person_ends_in_its_turn_posts_nothing(pool: PgPool) {
    let (scene, node, bot, mut thread) = working(&pool).await;

    node.says(&mut thread, "working", &[message("Half way.")])
        .await;
    node.ended_by_the_person(&thread).await;

    assert_eq!(scene.round(204).await.ended, 1);
    assert_ne!(scene.active_run(&bot).await, json!(thread.launch));
    assert_eq!(scene.github.replies(), Vec::new(), "the turn did not end");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_265_a_run_on_a_node_with_an_open_question_waits_for_the_person(pool: PgPool) {
    const REQUEST: &str = "00000000-0000-4000-8000-000000000031";
    let (scene, node, bot, mut thread) = working(&pool).await;

    let asked = json!({"change": "asked", "request": REQUEST,
        "detail": {"kind": "question", "questions": []}});
    let first = [
        message("Which branch?"),
        turn_ended("completed"),
        prompt(),
        turn_started(),
        asked,
        state("needs_you"),
    ];
    node.says(&mut thread, "needs_you", &first).await;
    let round = scene.round(204).await;
    assert_eq!((round.ended, round.started), (0, 0), "{round:?}");
    assert_eq!(scene.active_run(&bot).await, json!(thread.launch));
    assert_eq!(scene.github.replies(), Vec::new(), "it waits in Needs you");

    let answered = [
        json!({"change": "closed", "request": REQUEST, "answer": null}),
        message(DONE),
        turn_ended("completed"),
        state("idle"),
    ];
    node.says(&mut thread, "idle", &answered).await;
    assert_eq!(scene.round(205).await.ended, 1);
    assert_eq!(scene.github.replies(), [(3, DONE.to_owned())]);
}
