//! H91 image rollback: the machine of a rollback and the per-key limit of container work.
use super::{
    super::{DOCKER_HOST, PVE_01},
    BACK, PgPool, Value, Work, api_key, back, code, count, installed, json, replaced,
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h179_a_rollback_goes_to_the_machine_that_now_has_the_installation(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = installed(&work, PVE_01).await;
    replaced(&work, (&daemon, PVE_01), DOCKER_HOST).await;

    let queued = work.daemons.operate(BACK, back()).await;
    assert_eq!(
        queued["data"]["queueApplicationBack"]["deviceId"], DOCKER_HOST,
        "{queued}"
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
