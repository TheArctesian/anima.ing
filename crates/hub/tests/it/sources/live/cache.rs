//! A reply that is not 2xx is not held, and a paused account serves nothing held (PRJ-032,
//! K-E1 Section 13.1).

use anima_hub::engine::sources::{Keep, LiveFailure, ask};
use chrono::TimeDelta;
use sqlx::PgPool;

use super::{PULLS, get, live_kit, ok, reply};
use crate::hub::start;

fn secs(n: i64) -> TimeDelta {
    TimeDelta::seconds(n)
}

const KEEP: Keep = Keep::for_seconds(30);

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn prj_032_a_reply_that_is_not_2xx_is_returned_and_not_held(pool: PgPool) {
    let (kit, id) = live_kit(&pool).await;
    kit.stub.reply(PULLS, reply(404, &[], "{}"));

    let missing = ask(&kit.at(start()), id, &get(PULLS), KEEP).await.unwrap();
    ask(&kit.at(start()), id, &get(PULLS), KEEP).await.unwrap();

    assert_eq!(missing.response().status, 404);
    assert_eq!(kit.stub.gets().len(), 2);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn prj_032_a_paused_account_serves_nothing_held(pool: PgPool) {
    let (kit, id) = live_kit(&pool).await;
    kit.stub.reply(PULLS, ok("[1]"));
    ask(&kit.at(start()), id, &get(PULLS), KEEP).await.unwrap();
    sqlx::query("UPDATE sources.accounts SET paused_at = now()")
        .execute(&pool)
        .await
        .unwrap();

    let paused = ask(&kit.at(start() + secs(1)), id, &get(PULLS), KEEP).await;

    assert_eq!(paused.unwrap_err(), LiveFailure::Paused);
    assert_eq!(kit.stub.gets(), [PULLS]);
}
