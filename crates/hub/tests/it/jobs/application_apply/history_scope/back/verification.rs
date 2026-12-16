//! H128 requires a verified installation both before queue commit and under the dispatch lock.
use super::{
    APPLICATION, Actor, PVE_01, PgPool, QUEUE, StatusCode, Work, code, enqueue, finish, hosting,
    installed, json, queue, waiting,
};

async fn refused(work: &Work, pool: &PgPool) {
    let result = work.daemons.operate(QUEUE, json!({"id":APPLICATION})).await;
    assert_eq!(code(&result), "CONFLICT", "{result}");
    assert_eq!(
        result["errors"][0]["message"],
        "Rollback requires a verified installation on this machine."
    );
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM jobs.jobs WHERE work_type='application_back'")
            .fetch_one(pool)
            .await
            .unwrap();
    assert_eq!(count, 0);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn h128_back_requires_a_verified_apply_even_on_a_preexisting_binding(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    refused(&work, &pool).await;
    finish(&work, &daemon, ("application_apply", "done")).await;
    sqlx::query(
        "UPDATE jobs.application_machines SET history_legacy=true,history_known=false,history_installed=false",
    )
    .execute(&pool).await.unwrap();
    refused(&work, &pool).await;
    enqueue(&work, PVE_01, (false, Actor::for_tests()))
        .await
        .unwrap();
    refused(&work, &pool).await;
    finish(&work, &daemon, ("application_apply", "done")).await;
    queue(&work).await;
    let (ordinal, kind): (i64, String) = sqlx::query_as(
        "SELECT work.ordinal, work.kind FROM jobs.application_history_work work
         JOIN jobs.jobs job ON job.id=work.job_id WHERE job.work_type='application_back'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(ordinal, 3);
    assert_eq!(kind, "back");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn h128_back_refuses_null_and_substituted_classifications(pool: PgPool) {
    let (work, daemon) = installed(&pool).await;
    queue(&work).await;
    let mut offer = hosting(PVE_01, &json!([]));
    offer["types"] = json!(["application_back"]);
    for kind in [None, Some("install"), Some("update"), Some("remove")] {
        let changed = sqlx::query(
            "UPDATE jobs.application_history_work SET kind=$1
             WHERE job_id IN (SELECT id FROM jobs.jobs WHERE work_type='application_back')",
        )
        .bind(kind)
        .execute(&pool)
        .await
        .unwrap();
        assert_eq!(changed.rows_affected(), 1);
        assert_eq!(work.claim(&daemon, &offer).await.0, StatusCode::NO_CONTENT);
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn h128_back_rechecks_verification_after_waiting_for_admission(pool: PgPool) {
    let (work, _) = installed(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    let owner: i32 = sqlx::query_scalar(
        "SELECT pg_backend_pid() FROM devices.devices WHERE id::text=$1 FOR UPDATE",
    )
    .bind(PVE_01)
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    let (result, ()) = tokio::join!(
        work.daemons.operate(QUEUE, json!({"id":APPLICATION})),
        async {
            waiting(&pool, owner, "%FROM devices.devices%FOR UPDATE%").await;
            sqlx::query("UPDATE jobs.application_machines SET history_installed=false")
                .execute(&mut *tx)
                .await
                .unwrap();
            tx.commit().await.unwrap();
        }
    );
    assert_eq!(code(&result), "CONFLICT", "{result}");
    refused(&work, &pool).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn h128_back_rechecks_the_binding_after_the_dispatch_scan(pool: PgPool) {
    let (work, daemon) = installed(&pool).await;
    queue(&work).await;
    let mut offer = hosting(PVE_01, &json!([]));
    offer["types"] = json!(["application_back"]);
    let mut tx = pool.begin().await.unwrap();
    let owner: i32 = sqlx::query_scalar(
        "UPDATE jobs.application_machines SET history_installed=false RETURNING pg_backend_pid()",
    )
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    let (result, ()) = tokio::join!(work.claim(&daemon, &offer), async {
        waiting(&pool, owner, "%FOR UPDATE OF binding, work%").await;
        tx.commit().await.unwrap();
    });
    assert_eq!(result.0, StatusCode::NO_CONTENT);
    assert_eq!(work.claim(&daemon, &offer).await.0, StatusCode::NO_CONTENT);
    let (state, attempt): (String, i32) =
        sqlx::query_as("SELECT state,attempt FROM jobs.jobs WHERE work_type='application_back'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(state, "queued");
    assert_eq!(attempt, 0);
}
