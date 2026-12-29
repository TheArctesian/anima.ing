//! Exercise the H89 claim written even by Hubs with no applied-source support.
//! No real upgrade, supervision, device access or restore is performed here.

use super::{COMPOSE, Fixture, PVE_01, PgPool, application, json, queue, sha, stage};

async fn queued(pool: &PgPool) -> (Fixture, String) {
    let fixture = Fixture::new(pool).await;
    stage(&fixture.forge, &sha(7), COMPOSE);
    let app = application(&queue(&fixture.forge, "main", "PINNED").await);
    (fixture, app)
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h87_old_writer_replacing_enrollment_cannot_reuse_queued_source(pool: PgPool) {
    let (fixture, app) = queued(&pool).await;
    // The old enrollment transaction retires H89 work but leaves the H87 stamp.
    let removed = sqlx::query("DELETE FROM jobs.application_configuration_work")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(removed.rows_affected(), 1);
    let item = fixture.start("application_apply").await;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM jobs.application_repository_source")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
    fixture.done(&item).await;
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h87_another_attempt_before_done_prevents_settlement(pool: PgPool) {
    let (fixture, app) = queued(&pool).await;
    let item = fixture.start("application_apply").await;
    let changed = sqlx::query("UPDATE jobs.application_configuration SET attempt = attempt + 1")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(changed.rows_affected(), 1);
    fixture.done(&item).await;
    let settled: bool =
        sqlx::query_scalar("SELECT settled_at IS NOT NULL FROM jobs.application_repository_source")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!settled);
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h87_older_writer_back_cannot_leave_a_visible_apply(pool: PgPool) {
    let (fixture, app) = queued(&pool).await;
    let item = fixture.start("application_apply").await;
    fixture.done(&item).await;
    assert_eq!(fixture.read(&app, PVE_01, None).await["commit"], sha(7));
    let back = restore_source_during_back(&pool, &fixture, &app).await;
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
    fixture.done(&back).await;
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
}

async fn restore_source_during_back(pool: &PgPool, fixture: &Fixture, app: &str) -> super::Value {
    sqlx::query("CREATE TABLE jobs.before_settings AS TABLE jobs.application_configuration")
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("CREATE TABLE jobs.before_back AS TABLE jobs.application_repository_source")
        .execute(pool)
        .await
        .unwrap();
    let requested = fixture
        .forge
        .kit
        .post(
            "mutation($app: ID!) { queueApplicationBack(applicationId: $app) { id } }",
            json!({"app":app}),
        )
        .await;
    assert!(
        requested["data"]["queueApplicationBack"]["id"].is_string(),
        "{requested}"
    );
    let back = fixture.start("application_back").await;
    // Recover just the stale H87 row to reproduce the old writer's omission.
    // H89 still follows the real claim even without a configuration payload.
    let restored =
        sqlx::query("INSERT INTO jobs.application_repository_source TABLE jobs.before_back")
            .execute(pool)
            .await
            .unwrap();
    assert_eq!(restored.rows_affected(), 1);
    back
}

// A known restore of *both* records needs an external hold. Exercise only
// its database step. This cannot prove that older pools, supervisors and
// workers are fenced or detect a rollback hidden from the administrator.
pub(super) async fn retire_restored_evidence(pool: &PgPool) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "LOCK TABLE jobs.jobs, jobs.application_machines, jobs.application_configuration,
          jobs.application_configuration_work, jobs.application_repository_source,
          jobs.application_repository_work IN ACCESS EXCLUSIVE MODE NOWAIT",
    )
    .execute(&mut *tx)
    .await?;
    let unsettled: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM jobs.jobs WHERE kind = 'host'
                         AND state NOT IN ('done', 'failed', 'stopped'))",
    )
    .fetch_one(&mut *tx)
    .await?;
    if unsettled {
        tx.rollback().await?;
        return Ok(false);
    }
    sqlx::query("DELETE FROM jobs.application_repository_source")
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM jobs.application_repository_work")
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(true)
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h87_supervised_restore_refuses_unsettled_work_then_retires_both_records(pool: PgPool) {
    let (fixture, app) = queued(&pool).await;
    assert!(!retire_restored_evidence(&pool).await.unwrap());
    let item = fixture.start("application_apply").await;
    assert!(!retire_restored_evidence(&pool).await.unwrap());
    let report = fixture.done(&item).await;
    assert_eq!(fixture.read(&app, PVE_01, None).await["commit"], sha(7));

    let back = restore_source_during_back(&pool, &fixture, &app).await;
    fixture.done(&back).await;
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
    sqlx::query("DELETE FROM jobs.application_configuration")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO jobs.application_configuration TABLE jobs.before_settings")
        .execute(&pool)
        .await
        .unwrap();
    // Negative control in isolation: rolling back both records reproduces
    // the old proof despite a newer Back. Neither row can detect this.
    assert_eq!(fixture.read(&app, PVE_01, None).await["commit"], sha(7));

    // The backup contains the matching pair. Never expose either row before
    // retirement. A competing session means continued hold, not success.
    let mut writer = pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE jobs.application_repository_work IN ROW EXCLUSIVE MODE")
        .execute(&mut *writer)
        .await
        .unwrap();
    let busy = retire_restored_evidence(&pool).await.unwrap_err();
    assert_eq!(
        busy.as_database_error()
            .and_then(sqlx::error::DatabaseError::code)
            .as_deref(),
        Some("55P03")
    );
    writer.rollback().await.unwrap();
    assert!(retire_restored_evidence(&pool).await.unwrap());
    let remaining: i64 =
        sqlx::query_scalar("SELECT count(*) FROM jobs.application_repository_work")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(remaining, 0);
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
    let replay = fixture.post("report", report).await;
    assert_eq!(replay.0, super::StatusCode::OK, "{replay:?}");
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
}
