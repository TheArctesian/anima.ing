//! Task TH193: the triggers that do not become a run. A start that the runner refuses waits again;
//! an event that waited 24 hours is refused; an edited comment refuses its trigger at once with
//! `EDITED` (THR-265; K12 Section 5.4; R-NEW-botruns).

use std::sync::atomic::Ordering;

use serde_json::json;
use sqlx::PgPool;

use super::{INSTRUCTIONS, Scene, at, started, triggers, waiting_bot};

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th193_k12_5_4_a_start_that_the_runner_refuses_waits_again(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    assert_eq!(scene.round(201).await.started, 1);
    let start = started(&mut scene).await;
    let refused = json!({"type": "state", "run": start.run.to_string(), "state": "refused", "cause": "slots_full"});
    scene.send(&refused).await;
    scene.settled(&bot).await;
    let shown = triggers(&scene.bots, &bot).await;
    assert_eq!(
        (shown[0]["outcome"].clone(), shown[0]["reason"].clone()),
        (json!("WAITING"), json!("RUNNER_NOT_READY"))
    );
    assert_eq!(scene.github.revoked.load(Ordering::SeqCst), 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th193_thr_265_an_event_that_waited_24_hours_is_refused(pool: PgPool) {
    let scene = Scene::new(&pool).await;
    let made = scene.bots.make("mentions", INSTRUCTIONS).await;
    let bot = made["id"].as_str().expect("a bot").to_owned();
    sqlx::query(
        "INSERT INTO bots.triggers (id, bot_id, kind, reference, at, outcome, reason) \
         VALUES (gen_random_uuid(), $1::uuid, 'mention', 'issue#3', $2, 'waiting', 'terms_not_confirmed')",
    )
    .bind(&bot)
    .bind(at(0))
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(scene.round(23 * 60).await.refused, 0);
    assert_eq!(scene.round(24 * 60).await.refused, 1);
    let shown = triggers(&scene.bots, &bot).await;
    assert_eq!(
        (shown[0]["outcome"].clone(), shown[0]["reason"].clone()),
        (json!("REFUSED"), json!("WAITED_TOO_LONG"))
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th193_th198_2_an_edited_comment_refuses_its_trigger_at_once_with_edited(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    let mention: (uuid::Uuid,) = sqlx::query_as(
        "INSERT INTO bots.triggers (id, bot_id, kind, reference, at, outcome, reason) \
         VALUES (gen_random_uuid(), $1::uuid, 'mention', 'issue#3', $2, 'waiting', 'runner_not_ready') \
         RETURNING id",
    )
    .bind(&bot)
    .bind(at(100))
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO bots.events (bot_id, key, pending, trigger_id, at) VALUES ($1::uuid, 'comment:77', true, $2, $3)")
        .bind(&bot)
        .bind(mention.0)
        .bind(at(100))
        .execute(&pool)
        .await
        .unwrap();
    scene.github.edited.store(true, Ordering::SeqCst);

    assert_eq!(scene.round(201).await.started, 1, "the next trigger runs");
    let start = started(&mut scene).await;
    assert!(!start.prompt.expose().contains("an edited comment"));
    let shown = triggers(&scene.bots, &bot).await;
    let refused = shown
        .iter()
        .find(|t| t["reference"] == "issue#3")
        .expect("the mention");
    assert_eq!(
        (refused["outcome"].clone(), refused["reason"].clone()),
        (json!("REFUSED"), json!("EDITED")),
        "R-NEW-botruns: {shown:?}"
    );
}
