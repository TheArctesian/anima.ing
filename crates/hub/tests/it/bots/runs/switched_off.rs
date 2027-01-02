//! While Code is off the hub starts no run of a bot and reads no schedule; a run that is active still
//! ends, and what waited starts when Code is on again (EXT-022).

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{READY, STOP, Scene, at, confirm, hourly, started, ticking, triggers, waiting_bot};
use crate::hub::{error, set_code};

const RUN: &str = "mutation($input: RunBotInput!) { runBot(input: $input) { outcome } }";
const REQUEST: &str = "0190c000-0000-7000-8000-0000000000b1";

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn ext_022_a_waiting_run_starts_only_when_code_is_on_again(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;

    set_code(&pool, false).await;
    let round = scene.starter.round_while_on(at(1)).await.unwrap();
    assert_eq!(round.started, 0);
    let input = json!({ "input": { "bot": bot, "request": REQUEST } });
    let refused = scene.bots.post(RUN, input).await;
    assert_eq!(error(&refused).1, "CONFLICT", "{refused}");

    set_code(&pool, true).await;
    let round = scene.starter.round_while_on(at(2)).await.unwrap();
    assert_eq!(round.started, 1);
    started(&mut scene).await;
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn ext_022_a_run_that_is_active_can_be_stopped(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    assert_eq!(scene.round(1).await.started, 1);
    started(&mut scene).await;

    set_code(&pool, false).await;
    scene.starter.round_while_on(at(2)).await.unwrap();
    assert!(!scene.active_run(&bot).await.is_null(), "it continues");
    let stopped = scene.bots.post(STOP, json!({ "id": bot })).await;
    assert!(stopped["errors"].is_null(), "{stopped}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn ext_022_a_time_of_the_schedule_writes_no_trigger(pool: PgPool) {
    let scene = Scene::new(&pool).await;
    let bot = hourly(&scene.bots, "hourly", None).await;
    confirm(&scene.bots, &bot).await;
    let ticking = ticking(&pool, &scene.bots, READY);

    set_code(&pool, false).await;
    ticking.round_while_on(at(61)).await.unwrap();
    assert_eq!(triggers(&scene.bots, &bot).await, [] as [Value; 0]);

    set_code(&pool, true).await;
    ticking.round_while_on(at(62)).await.unwrap();
    assert_eq!(triggers(&scene.bots, &bot).await.len(), 1);
}
