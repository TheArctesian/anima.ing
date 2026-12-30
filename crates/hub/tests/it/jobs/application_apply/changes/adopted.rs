//! H90 adopted stack control: model tests of the proposed preview check and outcome fence.
use chrono::{DateTime, Utc};

use super::{super::PVE_01, PgPool, StatusCode, Uuid, Value, Work, approve, json, offer, refused};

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
