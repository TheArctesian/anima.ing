//! H88 removal: the machine of a removal, what binds a queued removal to the claim, and a removal
//! whose outcome the machine did not report.
use super::{
    super::{DOCKER_HOST, PVE_01},
    APPLICATION, BACK, PgPool, REMOVE, StatusCode, TimeDelta, Work, api_key, back, final_report,
    installed, json, offer, removal, replaced, restarted, start,
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h179_a_removal_goes_to_the_machine_that_now_has_the_installation(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = installed(&work, PVE_01).await;
    replaced(&work, (&daemon, PVE_01), DOCKER_HOST).await;

    let queued = work.daemons.operate(REMOVE, removal(true, false)).await;
    assert_eq!(
        queued["data"]["queueApplicationRemove"]["deviceId"], DOCKER_HOST,
        "{queued}"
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
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h179_an_uncertain_removal_keeps_the_installation_verified(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = installed(&work, PVE_01).await;
    let queued = work.daemons.operate(REMOVE, removal(false, false)).await;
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

    let key = api_key(&work).await;
    let today = work.daemons.graphql(Some(&key), BACK, back()).await;
    assert_eq!(
        today["data"]["queueApplicationBack"]["state"], "queued",
        "{today}"
    );
}
