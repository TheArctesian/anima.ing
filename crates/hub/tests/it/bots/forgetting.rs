//! What the hub forgets of the events of bots each day (TH198, finding 3): the key of an old used
//! event that waits for no run, and an old refused trigger. A pending event and a recent one stay.

use anima_hub::fleet::bots::events::forget;
use chrono::TimeDelta;
use sqlx::PgPool;

use super::Bots;
use crate::hub::start;

async fn count(pool: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th198_old_event_keys_and_old_refusals_are_forgotten(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let id: String = bots.make("kept", "Fix it.").await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let now = start();
    for (key, pending, days) in [
        ("comment:1", false, 4),
        ("comment:2", true, 4),
        ("comment:3", false, 1),
    ] {
        sqlx::query(
            "INSERT INTO bots.events (bot_id, key, pending, at) VALUES ($1::uuid, $2, $3, $4)",
        )
        .bind(&id)
        .bind(key)
        .bind(pending)
        .bind(now - TimeDelta::days(days))
        .execute(&pool)
        .await
        .unwrap();
    }
    for (outcome, reason, days) in [
        ("refused", "not_on_list", 100),
        ("refused", "not_on_list", 10),
        ("waiting", "terms_not_confirmed", 100),
    ] {
        sqlx::query(
            "INSERT INTO bots.triggers (id, bot_id, kind, reference, at, outcome, reason) \
             VALUES (gen_random_uuid(), $1::uuid, 'mention', 'issue#3', $2, $3, $4)",
        )
        .bind(&id)
        .bind(now - TimeDelta::days(days))
        .bind(outcome)
        .bind(reason)
        .execute(&pool)
        .await
        .unwrap();
    }

    assert_eq!(forget(&pool, now).await.unwrap(), 2);
    let keys = "SELECT count(*) FROM bots.events";
    assert_eq!(
        count(&pool, keys).await,
        2,
        "the pending and the recent key stay"
    );
    let triggers = "SELECT count(*) FROM bots.triggers";
    assert_eq!(
        count(&pool, triggers).await,
        2,
        "a recent refusal and a wait stay"
    );
}
