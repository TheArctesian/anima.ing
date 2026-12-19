//! H88 removal: model tests of the proposed preview check and outcome fence, and a production
//! test of what binds a queued removal to the claim.
use super::{
    super::{DOCKER_HOST, PVE_01},
    APPLICATION, BACK, PgPool, REMOVE, StatusCode, TimeDelta, Work, api_key, approve, back,
    back_preview, final_report, installed, json, offer, receipt, refused, removal, removal_preview,
    replaced, restarted, start,
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../fixtures",
        scripts("devices", "application_changes")
    )
)]
async fn h179_model_a_removal_approval_binds_the_previewed_installation(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = installed(&work, PVE_01).await;
    let reviewed = removal_preview(&pool, PVE_01, (false, false), work.now()).await;
    let host = replaced(&work, (&daemon, PVE_01), DOCKER_HOST).await;

    let answer = approve(&work, Some(reviewed), (REMOVE, removal(false, false))).await;
    refused(
        &work,
        &answer,
        ("installation_changed", "application_remove", 1),
    )
    .await;
    let current = removal_preview(&pool, DOCKER_HOST, (false, false), work.now()).await;
    let answer = approve(&work, Some(current), (REMOVE, removal(false, false))).await;
    let id = answer["data"]["queueApplicationRemove"]["id"].clone();
    assert!(id.is_string(), "{answer}");
    let bound = receipt(&pool, current).await.map(|job| job.to_string());
    assert_eq!(bound.as_deref(), id.as_str());
    let other = approve(&work, Some(current), (REMOVE, removal(false, true))).await;
    refused(&work, &other, ("preview_mismatch", "application_remove", 2)).await;
    // The claim ends the wait of the receipt, so that the check of an equal waiting item of
    // today does not answer before the model.
    start(&work, &host, &offer(DOCKER_HOST, "application_remove")).await;
    let again = approve(&work, Some(current), (REMOVE, removal(false, false))).await;
    refused(&work, &again, ("preview_used", "application_remove", 2)).await;
    let old = work.now() - TimeDelta::minutes(5);
    let stale = removal_preview(&pool, DOCKER_HOST, (true, true), old).await;
    let late = approve(&work, Some(stale), (REMOVE, removal(true, true))).await;
    refused(&work, &late, ("expired", "application_remove", 2)).await;

    let today = approve(&work, None, (REMOVE, removal(true, false))).await;
    assert_eq!(
        today["data"]["queueApplicationRemove"]["deviceId"], DOCKER_HOST,
        "{today}"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h179_a_removal_queued_for_one_installation_never_reaches_its_replacement(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = installed(&work, PVE_01).await;
    let oldest = work.daemons.operate(REMOVE, removal(true, false)).await;
    assert_eq!(
        oldest["data"]["queueApplicationRemove"]["state"], "queued",
        "{oldest}"
    );
    // `replaced` claims and ends the oldest removal. The removal that it queues itself stays
    // with the earlier generation.
    let daemon = replaced(&work, (&daemon, PVE_01), PVE_01).await;

    let claim = work
        .claim(&daemon, &offer(PVE_01, "application_remove"))
        .await;
    assert_eq!(claim.0, StatusCode::NO_CONTENT, "{claim:?}");
    work.daemons.clock.advance(TimeDelta::minutes(10));
    assert_eq!(
        anima_hub::work::jobs::end_lost(work.queue(), work.now())
            .await
            .unwrap(),
        1
    );
    let (state, attempt, installed): (String, i32, bool) = sqlx::query_as(
        "SELECT job.state, job.attempt, binding.history_installed
         FROM jobs.jobs job, jobs.application_machines binding
         WHERE job.work_type = 'application_remove' AND job.state <> 'done'
           AND binding.application_id::text = $1",
    )
    .bind(APPLICATION)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((state.as_str(), attempt, installed), ("failed", 0, true));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../fixtures",
        scripts("devices", "application_changes")
    )
)]
async fn h179_model_an_uncertain_removal_keeps_the_installation_verified(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = installed(&work, PVE_01).await;
    let stale = removal_preview(&pool, PVE_01, (false, false), work.now()).await;
    let first = removal_preview(&pool, PVE_01, (false, false), work.now()).await;
    let queued = approve(&work, Some(first), (REMOVE, removal(false, false))).await;
    let id = queued["data"]["queueApplicationRemove"]["id"].clone();
    let item = start(&work, &daemon, &offer(PVE_01, "application_remove")).await;
    restarted(&work, &daemon, PVE_01).await;

    let status = work
        .daemons
        .operate(
            "query($id: ID!) { applicationRemove(id: $id) { state reason removed { containers { count } } } }",
            json!({"id":id}),
        )
        .await;
    assert_eq!(
        status["data"]["applicationRemove"],
        json!({"state":"failed","reason":"orphan","removed":null})
    );
    let late = work.report(&daemon, &final_report(&item, "done")).await;
    assert_eq!(late.0, StatusCode::CONFLICT, "{late:?}");
    let installed: bool = sqlx::query_scalar(
        "SELECT history_installed FROM jobs.application_machines WHERE application_id::text = $1",
    )
    .bind(APPLICATION)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(installed);

    work.daemons.clock.advance(TimeDelta::seconds(1));
    let rollback = back_preview(&pool, PVE_01, work.now()).await;
    let answer = approve(&work, Some(rollback), (BACK, back())).await;
    refused(&work, &answer, ("outcome_unknown", "application_back", 0)).await;
    let key = api_key(&work).await;
    let today = work.daemons.graphql(Some(&key), BACK, back()).await;
    assert_eq!(
        today["data"]["queueApplicationBack"]["state"], "queued",
        "{today}"
    );
    let answer = approve(&work, Some(stale), (REMOVE, removal(false, false))).await;
    refused(&work, &answer, ("outcome_unknown", "application_remove", 1)).await;
    let fresh = removal_preview(&pool, PVE_01, (false, false), work.now()).await;
    let answer = approve(&work, Some(fresh), (REMOVE, removal(false, false))).await;
    assert_eq!(
        answer["data"]["queueApplicationRemove"]["state"], "queued",
        "{answer}"
    );
}
