//! Task TH193: `runBot` writes one trigger of the kind MANUAL that the gates decide, a retry gives
//! the same trigger, and the next round starts it (THR-264, THR-276, THR-279; R-NEW-botruns).

use anima_hub::fleet::bots::schedule::Window;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Scene, confirm, hourly, started, triggers};
use crate::bots::code;
use crate::hub::start;

const RUN: &str = "mutation($input: RunBotInput!) { runBot(input: $input) { id bot kind outcome reason thread } }";
const PAUSE: &str = "mutation($id: ID!) { pauseBot(id: $id) { skippedWhilePaused } }";
const REQUEST: &str = "0190c000-0000-7000-8000-0000000000a1";

async fn run_bot(scene: &Scene, bot: &str, request: &str) -> Value {
    let input = json!({ "input": { "bot": bot, "request": request } });
    scene.bots.post(RUN, input).await
}

fn answer(response: &Value) -> (Value, Value, Value) {
    let trigger = &response["data"]["runBot"];
    assert!(response["errors"].is_null(), "{response}");
    (
        trigger["kind"].clone(),
        trigger["outcome"].clone(),
        trigger["reason"].clone(),
    )
}

async fn audited(pool: &PgPool) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM events.audit_log WHERE change::jsonb ->> 'kind' = 'manual'",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th193_thr_264_run_bot_waits_and_the_next_round_starts_its_run(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = hourly(&scene.bots, "by-hand", None).await;
    confirm(&scene.bots, &bot).await;

    let made = run_bot(&scene, &bot, REQUEST).await;
    assert_eq!(
        answer(&made),
        (json!("MANUAL"), json!("WAITING"), json!("RUNNER_NOT_READY")),
        "a wait is the answer, not an error"
    );
    assert_eq!(audited(&pool).await, 1, "one audit entry");

    assert_eq!(scene.round(1).await.started, 1);
    let start = started(&mut scene).await;
    let shown = triggers(&scene.bots, &bot).await;
    assert_eq!(
        (&shown[0]["kind"], &shown[0]["outcome"]),
        (&json!("MANUAL"), &json!("STARTED")),
        "{shown:?}"
    );
    assert_eq!(scene.round(2).await.started, 0, "one run for one press");
    assert!(start.prompt.expose().contains("INSTRUCTIONS-MARKER"));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th193_run_bot_gives_the_same_trigger_for_a_retry_and_refuses_a_taken_request(
    pool: PgPool,
) {
    let scene = Scene::new(&pool).await;
    let bot = hourly(&scene.bots, "by-hand", None).await;
    let other = hourly(&scene.bots, "other", None).await;

    let first = run_bot(&scene, &bot, REQUEST).await;
    assert_eq!(
        answer(&first),
        (
            json!("MANUAL"),
            json!("WAITING"),
            json!("TERMS_NOT_CONFIRMED")
        )
    );
    let again = run_bot(&scene, &bot, REQUEST).await;
    assert_eq!(again["data"]["runBot"]["id"], first["data"]["runBot"]["id"]);
    assert_eq!(
        triggers(&scene.bots, &bot).await.len(),
        1,
        "a retry writes nothing"
    );
    assert_eq!(audited(&pool).await, 1);

    let taken = run_bot(&scene, &other, REQUEST).await;
    assert_eq!(code(&taken), "CONFLICT", "{taken}");
    assert_eq!(triggers(&scene.bots, &other).await, Vec::<Value>::new());
    let bad = run_bot(&scene, &bot, "not-a-uuid").await;
    assert_eq!(code(&bad), "VALIDATION", "{bad}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th193_thr_279_run_bot_of_a_paused_bot_is_skipped_and_counted(pool: PgPool) {
    let scene = Scene::new(&pool).await;
    let bot = hourly(&scene.bots, "by-hand", None).await;
    confirm(&scene.bots, &bot).await;
    let paused = scene.bots.post(PAUSE, json!({ "id": bot })).await;
    assert!(paused["errors"].is_null(), "{paused}");

    let made = run_bot(&scene, &bot, REQUEST).await;
    assert_eq!(
        answer(&made),
        (json!("MANUAL"), json!("SKIPPED"), json!("PAUSED"))
    );
    let counted = scene.bots.post(PAUSE, json!({ "id": bot })).await;
    assert_eq!(counted["data"]["pauseBot"]["skippedWhilePaused"], 1);
    assert_eq!(scene.round(1).await.started, 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th193_thr_276_a_limited_account_starts_no_run_and_its_trigger_says_limited(pool: PgPool) {
    let reached = Window {
        reached: true,
        resets_at: Some(start() + TimeDelta::hours(3)),
    };
    let scene = Scene::with_windows(&pool, vec![reached]).await;
    let bot = hourly(&scene.bots, "by-hand", None).await;
    confirm(&scene.bots, &bot).await;
    let made = run_bot(&scene, &bot, REQUEST).await;
    assert_eq!(
        answer(&made).1,
        json!("WAITING"),
        "the trigger waits for the reset"
    );
    assert_eq!(
        scene.round(1).await.started,
        0,
        "OD-THR135 B: no run while Limited"
    );
    let shown = triggers(&scene.bots, &bot).await;
    assert_eq!(
        (&shown[0]["outcome"], &shown[0]["reason"]),
        (&json!("WAITING"), &json!("LIMITED")),
        "{shown:?}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th193_thr_276_a_window_whose_reset_passed_limits_nothing(pool: PgPool) {
    let passed = Window {
        reached: true,
        resets_at: Some(start() - TimeDelta::minutes(1)),
    };
    let mut scene = Scene::with_windows(&pool, vec![passed]).await;
    let bot = hourly(&scene.bots, "by-hand", None).await;
    confirm(&scene.bots, &bot).await;
    run_bot(&scene, &bot, REQUEST).await;
    assert_eq!(scene.round(1).await.started, 1);
    started(&mut scene).await;
}
