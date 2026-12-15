use super::{
    Change, KEY, PgPool, TokenKind, Uuid, ask, change, input, issue, json, lookup, session,
};

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(
        path = "../../../../tests/fixtures",
        scripts("devices", "project_staging")
    )
)]
async fn a2t_stale_current_flag_replacement_and_fresh_review(pool: PgPool) {
    let hidden = json!({"data":{(KEY):null}});
    let browser = || session(2, TokenKind::Browser);
    let reinstall =
        Change("UPDATE jobs.application_machines SET history_generation=gen_random_uuid()");
    assert_eq!(
        issue(&pool, browser(), input(), Some(reinstall)).await,
        hidden
    );
    assert_eq!(lookup(&pool).await, hidden);
    change(
        &pool,
        "INSERT INTO projects.staging_reviews
      SELECT '00000000-0000-0000-0000-00000000000f',binding,2,project,service,owner,
             environment,application,device,history_generation,enrollment,false
        FROM projects.staging_reviews JOIN jobs.application_machines
          ON application=application_id AND device=device_id",
    )
    .await;
    // Recreate the original installation evidence without removing the newer review.
    change(
        &pool,
        "UPDATE jobs.application_machines SET history_generation=
        (SELECT installation FROM projects.staging_reviews WHERE revision=1)",
    )
    .await;
    assert_eq!(lookup(&pool).await, hidden);
    change(
        &pool,
        "UPDATE jobs.application_machines SET history_generation=
        (SELECT installation FROM projects.staging_reviews WHERE revision=2)",
    )
    .await;
    change(
        &pool,
        "UPDATE projects.staging_reviews SET current_review=false WHERE revision=1",
    )
    .await;
    change(
        &pool,
        "UPDATE projects.staging_reviews SET current_review=true WHERE revision=2",
    )
    .await;
    let mut fresh = input();
    fresh["revision"] = json!(2);
    assert_eq!(ask(&pool, browser(), fresh.clone()).await, hidden);
    fresh["reviewId"] = json!(Uuid::from_u128(15));
    assert_eq!(
        ask(&pool, browser(), fresh).await["data"][KEY]["revision"],
        2
    );
    assert_eq!(lookup(&pool).await, hidden);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(
        path = "../../../../tests/fixtures",
        scripts("devices", "project_staging")
    )
)]
async fn a2t_scope_and_pending_removal(pool: PgPool) {
    let hidden = json!({"data":{(KEY):null}});
    for (field, original) in [
        ("eligible=false", "eligible=true"),
        ("settled=false", "settled=true"),
        (
            "service=gen_random_uuid()",
            "service=(SELECT service FROM projects.staging_reviews)",
        ),
        (
            "device=gen_random_uuid()",
            "device=(SELECT device FROM projects.staging_reviews)",
        ),
        (
            "application=gen_random_uuid()",
            "application=(SELECT application FROM projects.staging_reviews)",
        ),
    ] {
        change(&pool, &format!("UPDATE projects.staging_scope SET {field}")).await;
        assert_eq!(lookup(&pool).await, hidden);
        change(
            &pool,
            &format!("UPDATE projects.staging_scope SET {original}"),
        )
        .await;
    }
    assert!(lookup(&pool).await["data"][KEY].is_object());
    change(&pool, "INSERT INTO jobs.jobs
        (id,work_type,kind,machine_id,parameters,limit_seconds,limit_idle_seconds,
         limit_memory_bytes,limit_disk_bytes,limit_orphan_seconds,state,created_at,state_changed_at)
        SELECT gen_random_uuid(),'application_remove','host',device,jsonb_build_object('application',application),
               60,30,1024,1024,30,'queued',now(),now() FROM projects.staging_scope").await;
    assert_eq!(lookup(&pool).await, hidden);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(
        path = "../../../../tests/fixtures",
        scripts("devices", "project_staging")
    )
)]
async fn a2t_publication_rechecks_enrollment_and_parent(pool: PgPool) {
    let command = || session(4, TokenKind::CommandLine);
    let replaced =
        Change("UPDATE metrics.daemons SET threshold_enrollment_generation=gen_random_uuid()");
    assert_eq!(
        issue(&pool, command(), input(), Some(replaced)).await,
        json!({"data":{(KEY):null}})
    );
    change(
        &pool,
        "UPDATE metrics.daemons SET threshold_enrollment_generation=
        (SELECT enrollment FROM projects.staging_reviews)",
    )
    .await;
    let expired =
        Change("UPDATE access.api_tokens SET expires_at='2030-01-01 00:00:00Z' WHERE kind='login'");
    assert_eq!(
        issue(&pool, command(), input(), Some(expired)).await["errors"][0]["extensions"]["code"],
        "FORBIDDEN"
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(
        path = "../../../../tests/fixtures",
        scripts("devices", "project_staging")
    )
)]
async fn a2t_another_valid_parent_still_invalidates_the_snapshot(pool: PgPool) {
    let reparent = Change(
        "UPDATE access.api_tokens SET parent_id='00000000-0000-0000-0000-000000000002'
        WHERE kind='command_line' AND parent_id IS NOT NULL",
    );
    let command = || session(4, TokenKind::CommandLine);
    assert_eq!(
        issue(&pool, command(), input(), Some(reparent)).await,
        json!({"data":{(KEY):null}})
    );
    assert!(ask(&pool, command(), input()).await["data"][KEY].is_object());
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(
        path = "../../../../tests/fixtures",
        scripts("devices", "project_staging")
    )
)]
async fn a2t_parent_and_device_deadlines_after_last_read(pool: PgPool) {
    use std::sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    };
    struct Elapsed(AtomicU8);
    impl super::Clock for Elapsed {
        fn now(&self) -> chrono::DateTime<chrono::Utc> {
            // Guard, then each of two snapshots samples before identity, device, and after commit.
            if self.0.fetch_add(1, Ordering::SeqCst) >= 6 {
                return super::now() + chrono::TimeDelta::minutes(1);
            }
            super::now()
        }
    }
    let command = || session(4, TokenKind::CommandLine);
    for sql in [
        "UPDATE access.api_tokens SET expires_at='2030-01-01 00:01:00Z' WHERE kind='login'",
        "UPDATE metrics.daemons SET expires_at='2030-01-01 00:01:00Z'",
    ] {
        change(&pool, sql).await;
        assert!(ask(&pool, command(), input()).await["data"][KEY].is_object());
        let clock = Arc::new(Elapsed(AtomicU8::new(0)));
        let result = super::read(&pool, command(), input(), (None, clock.clone())).await;
        assert_eq!(clock.0.load(Ordering::SeqCst), 7);
        assert_eq!(result, json!({"data":{(KEY):null}}));
        change(
            &pool,
            "UPDATE access.api_tokens SET expires_at='2031-01-01' WHERE kind='login'",
        )
        .await;
    }
}
