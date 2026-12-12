use chrono::TimeDelta;
use daemon_core::wire::{ApplicationAdmission, Switch, WorkKind, WorkType};
use sqlx::PgPool;
use uuid::Uuid;

use super::{at, claim_of, device};
use crate::work::jobs::{catalogue_overrides, store::hosting};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000002";

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn h75_probe_placement_respects_original_browser_deadline(pool: PgPool) {
    let mut tx = pool.begin().await.unwrap();
    let input = ApplicationAdmission {
        version: 1,
        request_id: Uuid::now_v7(),
        request_revision: 1,
        plan_digest: "a".repeat(64),
        application: Uuid::now_v7(),
        ports: Vec::new(),
    };
    let target = device(DEVICE);
    let probe = catalogue_overrides::enqueue_probe(&mut tx, target, &input, at(0))
        .await
        .unwrap();
    record_browser_deadline(&mut tx, &input, probe.id).await;

    let mut claim = claim_of(DEVICE);
    claim.applications = Switch::On;
    claim.kinds = vec![WorkKind::Host];
    claim.types = vec![
        WorkType::ApplicationAdmission,
        WorkType::CatalogueOverrideApply,
    ];
    let before = at(3) - TimeDelta::milliseconds(1);
    assert_eq!(
        hosting::next(&mut tx, target, (&claim, true, true, before))
            .await
            .unwrap()
            .unwrap()
            .id,
        probe.id
    );
    assert!(
        hosting::next(&mut tx, target, (&claim, true, true, at(3)))
            .await
            .unwrap()
            .is_none(),
        "the live 20-second clock does not extend the originating browser deadline"
    );
}

async fn record_browser_deadline(
    conn: &mut sqlx::PgConnection,
    input: &ApplicationAdmission,
    job: crate::ids::JobId,
) {
    sqlx::query(
        "INSERT INTO access.operators (id, username, password_hash, created_at)
         VALUES ($1, 'fixture', 'unused-by-this-test', $2)",
    )
    .bind(input.application)
    .bind(at(0))
    .execute(&mut *conn)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO access.api_tokens (id, operator_id, token_hash, scope, kind, created_at, expires_at)
         VALUES ($1, $2, decode($3, 'hex'), 'write', 'login', $4, $5)",
    )
    .bind(input.request_id)
    .bind(input.application)
    .bind(&input.plan_digest)
    .bind(at(0))
    .bind(at(50))
    .execute(&mut *conn)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO hosting.catalogue_override_requests
             (id, operator_id, requester_id, idempotency_key, proposal_digest, application_id,
              device_id, revision, intent, projection, created_at, expires_at)
         VALUES ($1, $2, $1, $1, decode($3, 'hex'), $2, $4, 1, '{}', '{}', $5, $6)",
    )
    .bind(input.request_id)
    .bind(input.application)
    .bind(&input.plan_digest)
    .bind(device(DEVICE))
    .bind(at(0))
    .bind(at(50))
    .execute(&mut *conn)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO hosting.catalogue_override_checks
              (request_id, job_id, device_id, enqueued_at, enqueued_until, sequence)
         VALUES ($1, $2, $3, $4, $5, 1)",
    )
    .bind(input.request_id)
    .bind(job)
    .bind(device(DEVICE))
    .bind(at(0))
    .bind(at(3))
    .execute(conn)
    .await
    .unwrap();
}
