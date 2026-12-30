//! H91 image rollback: model tests of the proposed preview check and outcome fence, and a
//! production test of the per-key limit of container work.
use super::{
    super::{DOCKER_HOST, PVE_01},
    BACK, PgPool, Value, Work, api_key, approve, back, back_preview, code, count, installed, json,
    refused, replaced,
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
