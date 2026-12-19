//! H90 adopted stack control: model tests of the proposed preview check and outcome fence.
use chrono::{DateTime, Utc};

use super::{
    super::PVE_01, PgPool, StatusCode, TimeDelta, Uuid, Value, Work, approve, count, json, offer,
    receipt, refused, restarted, start,
};

const QUEUE: &str = "mutation($input: AdoptedApplyInput!) {
    queueAdoptedApply(input: $input) { id state } }";

fn control(action: &str, pull: bool) -> Value {
    json!({"input":{"deviceId":PVE_01,"project":"tracks","action":action,"pull":pull}})
}

/// A claim that reports the adopted list of the machine (K10 Section 7, "The adopted list").
fn reporting(folder: Option<&str>) -> Value {
    let projects = folder.map_or_else(
        || json!([]),
        |folder| json!([{"name":"tracks","folder":folder,"files":[format!("{folder}/compose.yaml")]}]),
    );
    let mut claim = offer(PVE_01, "adopted_apply");
    claim["adopted"] = json!({"complete":true,"projects":projects});
    claim
}

async fn report(work: &Work, daemon: &str, folder: Option<&str>) {
    let answer = work.claim(daemon, &reporting(folder)).await;
    assert_eq!(answer.0, StatusCode::NO_CONTENT, "{answer:?}");
}

/// The model: the preview of the adoption that the Hub last stored for the machine.
async fn preview(pool: &PgPool, at: DateTime<Utc>) -> Uuid {
    sqlx::query_scalar("SELECT h179.preview_adopted($1::uuid, 'tracks', $2)")
        .bind(PVE_01)
        .bind(at)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../fixtures",
        scripts("devices", "application_changes")
    )
)]
async fn h179_model_an_adopted_approval_binds_the_previewed_adoption(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    report(&work, &daemon, Some("/srv/tracks")).await;
    let reviewed = preview(&pool, work.now()).await;
    report(&work, &daemon, Some("/srv/other")).await;
    let current = preview(&pool, work.now()).await;

    let answer = approve(&work, Some(reviewed), (QUEUE, control("UP", true))).await;
    refused(&work, &answer, ("adoption_changed", "adopted_apply", 0)).await;
    report(&work, &daemon, None).await;
    let answer = approve(&work, Some(current), (QUEUE, control("RESTART", false))).await;
    refused(&work, &answer, ("adoption_changed", "adopted_apply", 0)).await;
    let today = approve(&work, None, (QUEUE, control("UP", true))).await;
    assert_eq!(
        today["data"]["queueAdoptedApply"]["state"], "queued",
        "{today}"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../fixtures",
        scripts("devices", "application_changes")
    )
)]
async fn h179_model_an_uncertain_adopted_update_admits_another_update_today(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    report(&work, &daemon, Some("/srv/tracks")).await;
    let stale = preview(&pool, work.now()).await;
    let first = preview(&pool, work.now()).await;
    let queued = approve(&work, Some(first), (QUEUE, control("UP", true))).await;
    let id = queued["data"]["queueAdoptedApply"]["id"].clone();
    let bound = receipt(&pool, first).await.map(|job| job.to_string());
    assert_eq!(bound.as_deref(), id.as_str(), "{queued}");
    start(&work, &daemon, &reporting(Some("/srv/tracks"))).await;
    restarted(&work, &daemon, PVE_01).await;

    let answer = approve(&work, Some(stale), (QUEUE, control("RESTART", false))).await;
    refused(&work, &answer, ("outcome_unknown", "adopted_apply", 1)).await;
    let today = approve(&work, None, (QUEUE, control("UP", true))).await;
    assert_eq!(
        today["data"]["queueAdoptedApply"]["state"], "queued",
        "{today}"
    );
    work.daemons.clock.advance(TimeDelta::seconds(1));
    let fresh = preview(&pool, work.now()).await;
    let answer = approve(&work, Some(fresh), (QUEUE, control("RESTART", false))).await;
    assert_eq!(
        answer["data"]["queueAdoptedApply"]["state"], "queued",
        "{answer}"
    );
    assert_eq!(count(&pool, "adopted_apply").await, 3);
}
