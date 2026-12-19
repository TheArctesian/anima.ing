//! The memory policy of a copy after a keep (H100): the job, the load of the next report and the policy that the
//! node keeps are three facts. Production code of the Hub with synthetic daemon reports; the report after a failed
//! keep carries the values that the daemon test `h181_a_failed_keep_write_is_refused_but_its_values_stay_in_the_report_until_a_restart`
//! shows the daemon sends. The calls of `evidence` are calls of the MODEL.

use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};

use super::super::super::{Work, copies};
use super::super::{cleanup, end, loaded, model_claim, model_report};
use super::evidence::{Evidence, Gap, Held, KeepJob, held_policy, persisted_policy};
use super::validated;
use crate::daemon::harness::PVE_01;

const KEEP: &str =
    "mutation($id: ID!) { keepModelCopy(id: $id, keep: { pinned: true, idleSeconds: 60 }) }";
const LOAD: &str = "{ modelCopies { load { pinned idleSeconds readAt } } }";
const JOB: &str = "query($id: ID!) { job(id: $id) { job { state reason endedAt } } }";

/// Asks the keep, and lets the daemon end it in `state` with `result`.
async fn keep(work: &Work, token: &str, copy: &Value, (state, result): (&str, Value)) -> Value {
    let asked = work.daemons.operate(KEEP, json!({ "id": copy })).await;
    let job = asked["data"]["keepModelCopy"].clone();
    assert!(job.is_string(), "{asked}");
    let (status, item) = work.claim(token, &model_claim(&json!([]))).await;
    assert_eq!(status, StatusCode::OK, "{item}");
    assert_eq!(item["type"], "model_keep");
    for step in ["preparing", "running"] {
        let (status, body) = work
            .report(token, &copies::report(&item, step, &json!({})))
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    end(work, token, (&item, state, result)).await;
    job
}

/// A report whose one server holds the copy ready with the pin and the idle time of the asked keep.
fn kept(copy: &Value) -> Value {
    let mut body = loaded(copy, "ready", "b8100");
    let entry = &mut body["result"]["model"]["servers"][0]["models"][0];
    entry["pinned"] = json!(true);
    entry["idleSeconds"] = json!(60);
    body
}

fn time(value: &Value) -> DateTime<Utc> {
    value
        .as_str()
        .and_then(|text| text.parse().ok())
        .unwrap_or_else(|| panic!("a time: {value}"))
}

async fn facts(work: &Work, job: &Value) -> (Value, Value) {
    let load = work.daemons.operate(LOAD, json!({})).await;
    let job = work.daemons.operate(JOB, json!({ "id": job })).await;
    (
        load["data"]["modelCopies"][0]["load"].clone(),
        job["data"]["job"]["job"].clone(),
    )
}

fn judged(load: &Value, job: &Value) -> Evidence<(bool, u32)> {
    let held = Held {
        pinned: load["pinned"] == json!(true),
        idle_seconds: load["idleSeconds"]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(0),
        read_at: time(&load["readAt"]),
    };
    let ended = job["endedAt"].as_str().map(|_| time(&job["endedAt"]));
    let state = job["state"].as_str().unwrap_or_default();
    held_policy(
        Some(&held),
        Some(&KeepJob {
            state,
            ended_at: ended,
        }),
    )
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h181_after_a_failed_keep_the_load_shows_the_values_that_the_node_did_not_keep(
    pool: sqlx::PgPool,
) {
    copies::seed_library(&pool).await;
    let work = Work::new(&pool).await;
    let token = work.daemons.token_for(PVE_01).await;
    let copy = validated(&work, &token, "qwen3:8b-q4_k_m").await;
    work.daemons.clock.advance(TimeDelta::seconds(1));
    let failed =
        json!({ "outcome": "failed", "cause": "limit_disk", "seconds": 0, "cleanup": cleanup() });
    let job = keep(&work, &token, &copy, ("failed", failed)).await;
    work.daemons.clock.advance(TimeDelta::seconds(1));
    model_report(&work, &token, &kept(&copy)).await;

    let (load, ended) = facts(&work, &job).await;
    assert_eq!(
        (&ended["state"], &ended["reason"]),
        (&json!("FAILED"), &json!("limit_disk"))
    );
    assert_eq!(
        (&load["pinned"], &load["idleSeconds"]),
        (&json!(true), &json!(60)),
        "gap: the load gives the values of the failed keep, as if the node kept them"
    );
    assert_eq!(judged(&load, &ended), Evidence::Unknown(Gap::KeepNotDone));
    assert_eq!(persisted_policy(), Evidence::Unknown(Gap::NoDiskReading));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h181_after_a_done_keep_only_a_later_report_gives_the_held_policy(pool: sqlx::PgPool) {
    copies::seed_library(&pool).await;
    let work = Work::new(&pool).await;
    let token = work.daemons.token_for(PVE_01).await;
    let copy = validated(&work, &token, "qwen3:8b-q4_k_m").await;
    work.daemons.clock.advance(TimeDelta::seconds(1));
    let done = json!({ "outcome": "succeeded", "cause": null, "seconds": 0, "cleanup": cleanup() });
    let job = keep(&work, &token, &copy, ("done", done)).await;

    let (load, ended) = facts(&work, &job).await;
    assert_eq!(ended["state"], "DONE");
    assert_eq!(
        (&load["pinned"], &load["idleSeconds"]),
        (&json!(false), &json!(600)),
        "the load is of the report before the keep"
    );
    assert_eq!(
        judged(&load, &ended),
        Evidence::Unknown(Gap::ReportBeforeKeep)
    );

    work.daemons.clock.advance(TimeDelta::seconds(1));
    model_report(&work, &token, &kept(&copy)).await;
    let (load, ended) = facts(&work, &job).await;
    assert_eq!(judged(&load, &ended), Evidence::Known((true, 60)));
    assert_eq!(persisted_policy(), Evidence::Unknown(Gap::NoDiskReading));
}
