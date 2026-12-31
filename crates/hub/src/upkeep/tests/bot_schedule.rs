use std::sync::Arc;

use anima_hub::{
    clock::{Clock, FixedClock},
    fleet::bots::{model::Program, schedule::Start},
};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::upkeep::bot_schedule::node_facts;

/// `docker-host` of the K6 fixtures.
const NODE: &str = "0190a000-0000-7000-8002-000000000002";

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../tests/fixtures", scripts("devices"))
)]
async fn thr_338_the_schedule_learns_since_when_the_daemon_of_a_node_is_silent(pool: PgPool) {
    let silent: DateTime<Utc> = "2026-11-18T12:00:00Z".parse().unwrap();
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(silent));
    let nodes = node_facts(&pool, &clock);
    let start = Start {
        project: Uuid::nil().into(),
        folder: "/srv/a",
        program: Program::Codex,
    };
    sqlx::query(
        "INSERT INTO metrics.daemons (device_id, token_sha256, expires_at, last_batch_at) \
         VALUES ($1::uuid, sha256('a'), $2, $2)",
    )
    .bind(NODE)
    .bind(silent)
    .execute(&pool)
    .await
    .unwrap();
    let up = nodes.node(NODE.parse().unwrap(), start).await.unwrap();
    assert_eq!((up.up, up.silent_since), (true, None));

    sqlx::query("UPDATE metrics.daemons SET stale_at = $1")
        .bind(silent)
        .execute(&pool)
        .await
        .unwrap();
    let down = nodes.node(NODE.parse().unwrap(), start).await.unwrap();
    assert_eq!((down.up, down.silent_since), (false, Some(silent)));
}
