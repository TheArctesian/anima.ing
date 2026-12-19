//! Runtime reachability (H102): a server that listens, a router that lists the copy and a fresh report do not show
//! that the server serves the copy. Production code of the Hub with synthetic daemon reports; the calls of
//! `evidence` are calls of the MODEL.

use anima_hub::clock::Clock as _;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

use super::super::super::{Work, copies};
use super::super::{SERVER, loaded, model_report};
use super::evidence::{Answer, Evidence, Gap, Report, served};
use super::{catalogue, credential, route, validated};
use crate::{
    daemon::harness::{Daemons, PVE_01},
    hub::start,
};

const WINDOW: TimeDelta = TimeDelta::seconds(60);

fn server() -> Uuid {
    SERVER.parse().expect("the server ID")
}

/// The time of the last correct answer of the copy, from `compute.validations` and its job.
async fn answer(pool: &sqlx::PgPool, copy: &Value) -> Answer {
    let copy: Uuid = copy
        .as_str()
        .and_then(|id| id.parse().ok())
        .expect("a copy ID");
    let (server, ended_at): (Uuid, DateTime<Utc>) = sqlx::query_as(
        "SELECT v.server_id, j.ended_at FROM compute.validations v
         JOIN jobs.jobs j ON j.id = v.job_id WHERE v.copy_id = $1 AND j.state = 'done'",
    )
    .bind(copy)
    .fetch_one(pool)
    .await
    .expect("a validation that ended done");
    Answer { server, ended_at }
}

async fn setup(pool: &sqlx::PgPool) -> (Work, String, Value) {
    copies::seed_library(pool).await;
    let work = Work::new(pool).await;
    let token = work.daemons.token_for(PVE_01).await;
    let copy = validated(&work, &token, "qwen3:8b-q4_k_m").await;
    (work, token, copy)
}

/// The Hub as `main.rs` serves it, at `now`, and a model-address credential. Its sign-in ends the session of the
/// operator of `Work`, so a test makes it after its last report.
async fn reader(pool: &sqlx::PgPool, now: DateTime<Utc>) -> (Daemons, String) {
    let hub = Daemons::served(pool, now).await;
    let key = credential(&hub).await;
    (hub, key)
}

fn ready_and_loaded(routed: &Value, listed: &Value, copy: &Value) {
    assert_eq!(
        (
            &routed["resolved"]["copy"],
            &routed["load"],
            &routed["choice"]
        ),
        (copy, &json!("ready"), &json!("loaded")),
        "{routed}"
    );
    assert_eq!(
        listed[0]["anima"]["variants"][0]["copies"][0]["load"],
        "ready"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h181_a_report_whose_server_restarts_still_routes_its_copy_as_loaded(pool: sqlx::PgPool) {
    let (work, token, copy) = setup(&pool).await;
    let mut body = loaded(&copy, "ready", "b8100");
    body["result"]["model"]["servers"][0]["state"] = json!("restarting");
    model_report(&work, &token, &body).await;
    let (hub, key) = reader(&pool, start()).await;

    let routed = route(&hub, &key, "qwen3:8b-q4_k_m").await;
    let listed = catalogue(&hub).await;
    ready_and_loaded(&routed, &listed, &copy);
    let report = Report {
        ended_at: work.daemons.clock.now(),
        server: server(),
        server_state: "restarting",
        load: Some("ready"),
    };
    let last = answer(&pool, &copy).await;
    assert_eq!(
        served(&report, Some(&last), hub.clock.now(), WINDOW),
        Evidence::Unknown(Gap::ServerNotReady),
        "gap: the Hub drops the server state of the report, so the route and the catalogue cannot see this"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h181_a_fresh_report_routes_a_copy_whose_last_answer_is_old(pool: sqlx::PgPool) {
    let (work, token, copy) = setup(&pool).await;
    let last = answer(&pool, &copy).await;
    let report = |ended_at| Report {
        ended_at,
        server: server(),
        server_state: "ready",
        load: Some("ready"),
    };
    let now = work.daemons.clock.now();
    assert_eq!(
        served(&report(now), Some(&last), now, WINDOW),
        Evidence::Known(last.ended_at),
        "the probe answered just now on the server of the load"
    );

    work.daemons.clock.advance(TimeDelta::seconds(120));
    model_report(&work, &token, &loaded(&copy, "ready", "b8100")).await;
    let (hub, key) = reader(&pool, start() + TimeDelta::seconds(120)).await;
    let routed = route(&hub, &key, "qwen3:8b-q4_k_m").await;
    let listed = catalogue(&hub).await;
    ready_and_loaded(&routed, &listed, &copy);
    assert_eq!(
        served(
            &report(work.daemons.clock.now()),
            Some(&last),
            hub.clock.now(),
            WINDOW
        ),
        Evidence::Unknown(Gap::ListenerOnly),
        "a ready load in a fresh report is a listener and a router list, not an answer"
    );
}
