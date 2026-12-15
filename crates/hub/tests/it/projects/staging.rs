//! A2u. Run the disposable database model on one connection. Its independent synthetic
//! recovery record lives in that session and is outside the restored fixture tables.
//! This cannot model a durable external store, database login, or the browser transport.
use sqlx::PgPool;

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2u_staging_confirmation_and_recovery(pool: PgPool) {
    let mut db = pool.acquire().await.unwrap();
    for script in [
        include_str!("../../fixtures/staging_confirmation.sql"),
        include_str!("../../fixtures/staging_recovery.sql"),
        include_str!("../../fixtures/staging_cases.sql"),
    ] {
        sqlx::raw_sql(script).execute(&mut *db).await.unwrap();
    }
}
