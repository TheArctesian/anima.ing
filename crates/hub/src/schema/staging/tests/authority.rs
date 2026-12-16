//! Exercise synthetic owner records independently of authentication and application state.
use super::{
    Change, Identity, KEY, PgPool, TokenKind, Uuid, access, ask, change, input, issue, json,
    lookup, now, operator, session,
};

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(
        path = "../../../../tests/fixtures",
        scripts("devices", "project_staging")
    )
)]
async fn a2t_review_is_immutable_and_owner_specific(pool: PgPool) {
    for sql in [
        "UPDATE projects.staging_reviews SET review=gen_random_uuid()",
        "UPDATE projects.staging_reviews SET owner=gen_random_uuid()",
        "UPDATE projects.staging_reviews SET installation=gen_random_uuid()",
        "UPDATE projects.staging_reviews SET association=gen_random_uuid()",
        "DELETE FROM projects.staging_reviews",
        "DELETE FROM projects.staging_scope",
    ] {
        let error = sqlx::query(sql).execute(&pool).await.unwrap_err();
        assert_eq!(
            error.as_database_error().unwrap().code().as_deref(),
            Some("23514"),
            "{sql}"
        );
    }
    change(
        &pool,
        "INSERT INTO access.operators (id,username,password_hash,created_at)
         VALUES ('00000000-0000-0000-0000-000000000063','second','not-a-password','2029-01-01')",
    )
    .await;
    change(
        &pool,
        "INSERT INTO access.api_tokens (id,operator_id,token_hash,scope,kind,created_at,expires_at)
         SELECT '00000000-0000-0000-0000-000000000064',id,decode(repeat('64',32),'hex'),
                'write','browser','2029-01-01','2031-01-01'
         FROM access.operators WHERE username='second'",
    )
    .await;
    let mut other = operator();
    other.id = Uuid::from_u128(99).into();
    other.name = "second".into();
    let second = || {
        Identity::for_staging(
            other.clone(),
            TokenKind::Browser,
            (Uuid::from_u128(100), access::Declaration::default()),
            now() + chrono::TimeDelta::hours(1),
        )
    };
    let hidden = json!({"data":{(KEY):null}});
    assert_eq!(ask(&pool, second(), input()).await, hidden);
    assert!(lookup(&pool).await["data"][KEY].is_object());
    change(
        &pool,
        "UPDATE projects.staging_scope SET owner='00000000-0000-0000-0000-000000000063'",
    )
    .await;
    assert_eq!(ask(&pool, second(), input()).await, hidden);
    assert_eq!(lookup(&pool).await, hidden);
}

// Restore only the current owner evidence. A new review ID and revision are still required.
async fn next_review(pool: &PgPool, revision: i32) -> serde_json::Value {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO projects.staging_reviews
         SELECT gen_random_uuid(), r.binding, $1, s.project, s.service, s.owner,
                r.environment, s.application, s.device, r.installation, r.enrollment,
                s.registration, s.association, s.epoch, s.entitlement
           FROM projects.staging_scope s CROSS JOIN projects.staging_reviews r
          WHERE r.revision=1 RETURNING review",
    )
    .bind(revision)
    .fetch_one(pool)
    .await
    .unwrap();
    change(
        pool,
        "UPDATE projects.staging_scope SET current_review=
          (SELECT review FROM projects.staging_reviews ORDER BY revision DESC LIMIT 1)",
    )
    .await;
    json!({"bindingId":Uuid::from_u128(12),"revision":revision,"reviewId":id})
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(
        path = "../../../../tests/fixtures",
        scripts("devices", "project_staging")
    )
)]
async fn a2t_recheck_scope_before_return_and_refuse_revival(pool: PgPool) {
    let hidden = json!({"data":{(KEY):null}});
    let command = || session(4, TokenKind::CommandLine);
    let mut selected = input();
    let hold = Change("UPDATE projects.staging_scope SET settled=false");
    assert_eq!(
        issue(&pool, command(), selected.clone(), Some(hold)).await,
        hidden
    );
    change(&pool, "UPDATE projects.staging_scope SET settled=true").await;
    for (revision, sql) in (2..).zip([
        "UPDATE projects.staging_scope SET eligible=false",
        "UPDATE projects.staging_scope SET confirmed=false",
        "UPDATE projects.staging_scope SET registration=gen_random_uuid()",
        "UPDATE projects.staging_scope SET epoch=gen_random_uuid()",
        "UPDATE projects.staging_scope SET association=gen_random_uuid()",
        "UPDATE projects.staging_scope SET service=gen_random_uuid()",
        "UPDATE projects.staging_scope SET device=gen_random_uuid()",
        "UPDATE projects.staging_scope SET application=gen_random_uuid()",
    ]) {
        assert!(ask(&pool, command(), selected.clone()).await["data"][KEY].is_object());
        assert_eq!(
            issue(&pool, command(), selected.clone(), Some(Change(sql))).await,
            hidden,
            "{sql}"
        );
        change(
            &pool,
            "UPDATE projects.staging_scope s SET eligible=true, confirmed=true,
                 entitlement=1, registration=r.registration, association=r.association,
                 epoch=r.epoch, service=r.service, device=r.device, application=r.application
              FROM projects.staging_reviews r WHERE r.revision=1",
        )
        .await;
        assert_eq!(ask(&pool, command(), selected).await, hidden);
        selected = next_review(&pool, revision).await;
    }
    assert!(ask(&pool, command(), selected).await["data"][KEY].is_object());
    assert_eq!(lookup(&pool).await, hidden);
}
