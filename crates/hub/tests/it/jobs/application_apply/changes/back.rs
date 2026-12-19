//! H91 image rollback: model tests of the proposed preview check and outcome fence, and a
//! production test of the per-key limit of container work.
use anima_hub::{ids::JobId, work::jobs};
use daemon_core::wire::StopReason;

use super::{
    super::{DOCKER_HOST, PVE_01, operator},
    Actor, BACK, PgPool, REMOVE, TimeDelta, Value, Work, api_key, approve, back, back_preview,
    code, count, enqueue, installed, json, offer, refused, removal, replaced, settle, silence,
    start,
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../fixtures",
        scripts("devices", "application_changes")
    )
)]
async fn h179_model_a_rollback_approval_binds_the_previewed_installation(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = installed(&work, PVE_01).await;
    let reviewed = back_preview(&pool, PVE_01, work.now()).await;
    replaced(&work, (&daemon, PVE_01), DOCKER_HOST).await;

    let answer = approve(&work, Some(reviewed), (BACK, back())).await;
    refused(
        &work,
        &answer,
        ("installation_changed", "application_back", 0),
    )
    .await;
    let today = approve(&work, None, (BACK, back())).await;
    assert_eq!(
        today["data"]["queueApplicationBack"]["deviceId"], DOCKER_HOST,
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
async fn h179_model_an_uncertain_rollback_admits_a_second_rollback_today(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = installed(&work, PVE_01).await;
    let first = back_preview(&pool, PVE_01, work.now()).await;
    let queued = approve(&work, Some(first), (BACK, back())).await;
    assert_eq!(queued["data"]["queueApplicationBack"]["state"], "queued");
    start(&work, &daemon, &offer(PVE_01, "application_back")).await;
    silence(&work, 600).await;

    work.daemons.clock.advance(TimeDelta::seconds(1));
    let fresh = back_preview(&pool, PVE_01, work.now()).await;
    let answer = approve(&work, Some(fresh), (BACK, back())).await;
    refused(&work, &answer, ("outcome_unknown", "application_back", 1)).await;
    let key = api_key(&work).await;
    let today = work.daemons.graphql(Some(&key), BACK, back()).await;
    let second = &today["data"]["queueApplicationBack"];
    assert_eq!(second["state"], "queued", "{today}");

    let id: JobId = second["id"].as_str().unwrap().parse().unwrap();
    jobs::stop(
        work.queue(),
        (id, StopReason::Operator),
        operator(Actor::for_tests()),
        work.now(),
    )
    .await
    .unwrap()
    .unwrap();
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    settle(&work, (&daemon, PVE_01), "application_apply").await;
    let settled = back_preview(&pool, PVE_01, work.now()).await;
    let answer = approve(&work, Some(settled), (BACK, back())).await;
    assert_eq!(
        answer["data"]["queueApplicationBack"]["state"], "queued",
        "{answer}"
    );
}

/// An item that no machine claimed did nothing. Its end `orphan` with attempt 0 holds nothing.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../fixtures",
        scripts("devices", "application_changes")
    )
)]
async fn h179_model_an_unclaimed_removal_that_ends_orphan_holds_no_rollback(pool: PgPool) {
    let work = Work::new(&pool).await;
    installed(&work, PVE_01).await;
    let queued = work.daemons.operate(REMOVE, removal(false, false)).await;
    assert_eq!(
        queued["data"]["queueApplicationRemove"]["state"], "queued",
        "{queued}"
    );
    work.daemons.clock.advance(TimeDelta::minutes(10));
    assert_eq!(jobs::end_lost(work.queue(), work.now()).await.unwrap(), 1);
    let ended: (String, String, i32) = sqlx::query_as(
        "SELECT state, reason, attempt FROM jobs.jobs WHERE work_type = 'application_remove'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(ended, ("failed".to_owned(), "orphan".to_owned(), 0));

    let fresh = back_preview(&pool, PVE_01, work.now()).await;
    let answer = approve(&work, Some(fresh), (BACK, back())).await;
    assert_eq!(
        answer["data"]["queueApplicationBack"]["state"], "queued",
        "{answer}"
    );
}

async fn restart(work: &Work, key: &str, container: char) -> Value {
    let mutation =
        "mutation($input: ContainerActionInput!) { queueContainerAction(input: $input) { id } }";
    let input = json!({"input":{"deviceId":PVE_01,"containerId":container.to_string().repeat(64),"action":"RESTART"}});
    work.daemons.graphql(Some(key), mutation, input).await
}

/// Negative control of finding F6 of the record: the queue of a rollback drops the key name, so
/// the per-key limit of container work (6 a minute, `key_has_room`) does not count it.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h179_negative_control_a_key_rollback_is_outside_the_key_container_work_limit(
    pool: PgPool,
) {
    let work = Work::new(&pool).await;
    installed(&work, PVE_01).await;
    let key = api_key(&work).await;
    let rollback = work.daemons.graphql(Some(&key), BACK, back()).await;
    assert_eq!(
        rollback["data"]["queueApplicationBack"]["state"], "queued",
        "{rollback}"
    );
    for container in ['a', 'b', 'c', 'd', 'e', 'f'] {
        let answer = restart(&work, &key, container).await;
        assert!(
            answer["data"]["queueContainerAction"]["id"].is_string(),
            "{answer}"
        );
    }
    let refused = restart(&work, &key, '0').await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    assert_eq!(
        refused["errors"][0]["message"],
        "the API key reached its container work limit for this machine"
    );
    assert_eq!(count(&pool, "container_action").await, 6);
}
