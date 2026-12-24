//! A5e, OD-W63. The unactivated K2 proposal is exercised only in this test
//! database. The runtime role may not read or change it.
#[cfg(unix)]
mod restore;

use super::PgPool;

async fn isolated(pool: &PgPool) {
    let mut tx = pool.begin().await.unwrap();
    for script in [
        include_str!("../../../../src/work/projects/store/private_builds.sql"),
        include_str!("../../../fixtures/private_builds.sql"),
    ] {
        sqlx::raw_sql(script).execute(&mut *tx).await.unwrap();
    }
    tx.commit().await.unwrap();
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5e_unknown_readers_replacements_and_retired_decisions_are_denied(pool: PgPool) {
    isolated(&pool).await;
    sqlx::raw_sql(include_str!("../../../fixtures/private_recovery.sql"))
        .execute(&pool)
        .await
        .unwrap();
    for statement in [
        "SELECT * FROM private_builds.consumed",
        "SELECT * FROM private_builds.summary(NULL,NULL)",
        "UPDATE private_builds.continuity SET held=false",
        "DELETE FROM private_builds.retired",
        "CREATE TABLE private_builds.unexpected (id int)",
    ] {
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE anima_runtime")
            .execute(&mut *tx)
            .await
            .unwrap();
        let denied = sqlx::query(statement).execute(&mut *tx).await.unwrap_err();
        assert_eq!(
            denied.as_database_error().unwrap().code().as_deref(),
            Some("42501"),
            "{statement}"
        );
        tx.rollback().await.unwrap();
    }
}
