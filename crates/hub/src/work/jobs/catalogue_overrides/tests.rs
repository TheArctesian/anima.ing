use chrono::Utc;
use daemon_core::wire::CatalogueOverrideApply;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{ApplicationFiles, application_apply::watch, enqueue_apply};
use crate::{
    fleet::credentials::{Secret, test_vault},
    ids::DeviceId,
    work::jobs::{Job, store::history::binding},
};

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn h75_approved_apply_keeps_the_exact_h82_installation_lifetime(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let device = "0190a000-0000-7000-8002-000000000002".parse().unwrap();
    let application = Uuid::now_v7();
    let now = Utc::now();
    let job = enqueue_apply(
        &mut conn,
        &test_vault(),
        (
            device,
            CatalogueOverrideApply {
                version: 1,
                request_id: Uuid::now_v7(),
                request_revision: 1,
                plan_digest: "a".repeat(64),
                application,
                admission_id: Uuid::new_v4(),
                file_sha256: String::new(),
                environment_sha256: None,
                pull: true,
                keep: 1,
            },
        ),
        (
            ApplicationFiles {
                compose: Secret::from("services:\n  relay:\n    image: alpine:3.20\n".to_owned()),
                environment: None,
            },
            now,
        ),
    )
    .await
    .unwrap();
    let work: (String, bool, bool) = sqlx::query_as(
        "SELECT work.kind, work.generation = binding.history_generation, binding.history_installed
         FROM jobs.application_history_work work JOIN jobs.application_machines binding
           ON binding.application_id = work.application_id AND binding.device_id = work.device_id
         WHERE work.job_id = $1",
    )
    .bind(job.id)
    .fetch_one(&mut *conn)
    .await
    .unwrap();
    assert_eq!(work, ("install".to_owned(), true, false));

    watch::add(&mut conn, &job, now).await.unwrap();
    assert!(installed(&pool, application).await);

    sqlx::query(
        "UPDATE jobs.application_machines SET history_generation = gen_random_uuid(),
         history_installed = false WHERE application_id = $1",
    )
    .bind(application)
    .execute(&mut *conn)
    .await
    .unwrap();
    watch::add(&mut conn, &job, now).await.unwrap();
    assert!(!installed(&pool, application).await);
    assert_invalid_stamp(&mut conn, &job, (application, device)).await;
}

async fn assert_invalid_stamp(
    conn: &mut PgConnection,
    job: &Job,
    (application, device): (Uuid, DeviceId),
) {
    // Even a matching generation cannot make a stamp from another application current.
    sqlx::query(
        "UPDATE jobs.application_history_work SET application_id = gen_random_uuid(),
         generation = (SELECT history_generation FROM jobs.application_machines
                       WHERE application_id = $2 AND device_id = $3)
         WHERE job_id = $1",
    )
    .bind(job.id)
    .bind(application)
    .bind(device)
    .execute(&mut *conn)
    .await
    .unwrap();
    assert!(
        !binding::installed(conn, job, (application, device))
            .await
            .unwrap()
    );

    // A missing stamp cannot inherit the ordinary pre-upgrade apply fallback.
    sqlx::query("DELETE FROM jobs.application_history_work WHERE job_id = $1")
        .bind(job.id)
        .execute(&mut *conn)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE jobs.application_machines SET history_legacy = true WHERE application_id = $1",
    )
    .bind(application)
    .execute(&mut *conn)
    .await
    .unwrap();
    assert!(
        !binding::installed(conn, job, (application, device))
            .await
            .unwrap()
    );
}

async fn installed(pool: &PgPool, application: Uuid) -> bool {
    sqlx::query_scalar(
        "SELECT history_installed FROM jobs.application_machines WHERE application_id = $1",
    )
    .bind(application)
    .fetch_one(pool)
    .await
    .unwrap()
}
