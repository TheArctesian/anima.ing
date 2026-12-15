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
    let expired = Change("UPDATE access.api_tokens SET expires_at='2030-01-01' WHERE kind='login'");
    assert_eq!(
        issue(&pool, command(), input(), Some(expired)).await["errors"][0]["extensions"]["code"],
        "FORBIDDEN"
    );
}
