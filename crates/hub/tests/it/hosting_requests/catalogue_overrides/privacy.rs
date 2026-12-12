use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{DEVICE, Hub, key, set_operator, start};

const JOBS: &str = "{ jobs(first:1) { nodes { id reason placement } pageInfo { hasNextPage } } }";
const JOB: &str = "query($id:ID!) { job(id:$id) { job { id reason placement } log } }";
const AUDIT: &str = "{ audit(first:1,actorKind:HUB) {
    edges { node { targetId change operatorName } } pageInfo { hasNextPage } } }";

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h75_generic_jobs_and_historical_audit_omit_private_work(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let scoped = key(&hub, &login, "override", &["CATALOGUE_OVERRIDE_REQUEST"]).await;
    let ordinary = key(&hub, &login, "ordinary", &[]).await;

    let at = start() - TimeDelta::minutes(1);
    let public = job(&pool, at, "container_action", &[], 120).await;
    let probe = job(&pool, start(), "application_admission", &[], 8).await;
    let apply = job(
        &pool,
        start(),
        "catalogue_override_apply",
        &["compose_file"],
        1800,
    )
    .await;

    check_jobs(&hub, [&scoped, &ordinary, &login], public, [probe, apply]).await;
    check_historical_audit(
        &hub,
        &pool,
        [&scoped, &ordinary, &login],
        public,
        [probe, apply],
    )
    .await;
}

async fn check_jobs(hub: &Hub, tokens: [&str; 3], public: Uuid, private: [Uuid; 2]) {
    for token in tokens {
        let page = hub.post(Some(token), JOBS, json!({})).await;
        assert_eq!(
            page["data"]["jobs"]["nodes"][0]["id"],
            json!(public),
            "{page}"
        );
        assert_eq!(
            page["data"]["jobs"]["pageInfo"]["hasNextPage"], false,
            "{page}"
        );
        let detail = hub.post(Some(token), JOB, json!({"id": public})).await;
        assert_eq!(
            detail["data"]["job"]["job"]["id"],
            json!(public),
            "{detail}"
        );
        for id in private {
            let detail = hub.post(Some(token), JOB, json!({"id": id})).await;
            assert_eq!(detail, json!({"data":{"job":null}}));
        }
    }
}

async fn check_historical_audit(
    hub: &Hub,
    pool: &PgPool,
    tokens: [&str; 3],
    public: Uuid,
    [probe, apply]: [Uuid; 2],
) {
    let at = start() - TimeDelta::minutes(1);
    // Historical action details have no own type marker. The durable approval still
    // identifies them even when the job rows no longer exist.
    audit(pool, public, at, "end", json!({"reason":"ordinary"})).await;
    let request = Uuid::now_v7();
    for id in [probe, apply] {
        audit(
            pool,
            id,
            at,
            "accept",
            json!({"catalogueOverrideRequestId":request}),
        )
        .await;
        audit(
            pool,
            id,
            start(),
            "end",
            json!({"reason":"private collision"}),
        )
        .await;
    }
    sqlx::query("delete from jobs.jobs where id in ($1, $2)")
        .bind(probe)
        .bind(apply)
        .execute(pool)
        .await
        .unwrap();

    for token in tokens {
        let page = hub.post(Some(token), AUDIT, json!({})).await;
        assert_eq!(
            page["data"]["audit"]["edges"][0]["node"]["targetId"],
            json!(public),
            "{page}"
        );
        assert_eq!(
            page["data"]["audit"]["pageInfo"]["hasNextPage"], false,
            "{page}"
        );
    }
    let preserved: i64 = sqlx::query_scalar(
        "select count(*) from events.audit_log where change->>'reason' = 'private collision'",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(preserved, 2);
}

async fn job(pool: &PgPool, at: DateTime<Utc>, kind: &str, secrets: &[&str], seconds: i64) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "insert into jobs.jobs
         (id, work_type, kind, parameters, secrets, limit_seconds, limit_idle_seconds,
          limit_memory_bytes, limit_disk_bytes, limit_orphan_seconds, state, reason, machine_id,
          created_at, state_changed_at, ended_at)
         values ($1, $2, 'host', '{}'::jsonb, $3, $4, 1, 1, 1, 1,
          'failed', 'private collision', $5, $6, $6, $6)",
    )
    .bind(id)
    .bind(kind)
    .bind(secrets)
    .bind(seconds)
    .bind(DEVICE.parse::<Uuid>().unwrap())
    .bind(at)
    .execute(pool)
    .await
    .unwrap();
    id
}

async fn audit(pool: &PgPool, id: Uuid, at: DateTime<Utc>, action: &str, change: Value) {
    sqlx::query("select events.ensure_day_partition('audit_log', $1)")
        .bind(at)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "insert into events.audit_log (id, at, operator_id, operator_name, actor_kind, action,
         target_type, target_id, client_addr, change)
         values ($1, $2, $1, 'fixture', 'hub', $3, 'job', $4, '127.0.0.1', $5)",
    )
    .bind(Uuid::now_v7())
    .bind(at)
    .bind(action)
    .bind(id.to_string())
    .bind(change)
    .execute(pool)
    .await
    .unwrap();
}
