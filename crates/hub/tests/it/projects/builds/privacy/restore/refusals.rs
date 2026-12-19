//! A5f. A change that opens a held, closed store to a reader, or a reader that passes around
//! row security and grants, is a refusal of the restore check. Each case runs in a transaction
//! that is rolled back, so the roles and objects that it makes never leave it.

use sqlx::PgPool;
use uuid::Uuid;

use super::cluster::{codes, epoch, execute, restore_check};

/// A change and the codes that it gives. `{reader}` is a name of this test, `{owner}` the
/// database owner and `{database}` this database.
const CASES: [(&str, &[&str]); 10] = [
    (
        "CREATE ROLE {reader} LOGIN BYPASSRLS IN ROLE anima_runtime",
        &["privileged_reader"],
    ),
    (
        "CREATE ROLE {reader} LOGIN IN ROLE anima_runtime, pg_read_all_data",
        &["privileged_reader"],
    ),
    (
        "CREATE ROLE {reader} LOGIN SUPERUSER IN ROLE anima_runtime",
        &["privileged_reader"],
    ),
    (
        "CREATE ROLE {reader} LOGIN IN ROLE anima_runtime; GRANT {owner} TO {reader}",
        &["privileged_reader"],
    ),
    (
        "CREATE FUNCTION public.{reader}() RETURNS trigger LANGUAGE plpgsql
            AS 'BEGIN RETURN NEW; END';
        CREATE TRIGGER {reader} BEFORE INSERT ON private_builds.results
            FOR EACH ROW EXECUTE FUNCTION public.{reader}()",
        &["unexpected_object"],
    ),
    (
        "ALTER FUNCTION private_builds.summary(uuid, uuid) SECURITY DEFINER",
        &["unsafe_function"],
    ),
    (
        "CREATE ROLE {reader}; ALTER TABLE private_builds.results OWNER TO {reader}",
        &["foreign_owner", "non_owner_privilege"],
    ),
    (
        "CREATE POLICY {reader} ON private_builds.results USING (true)",
        &["policy_present"],
    ),
    (
        "ALTER DEFAULT PRIVILEGES IN SCHEMA private_builds GRANT SELECT ON TABLES TO anima_runtime",
        &["default_privilege"],
    ),
    (
        "GRANT CONNECT ON DATABASE {database} TO PUBLIC",
        &["public_connect"],
    ),
];

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5f_the_restore_check_refuses_open_objects_and_privileged_readers(pool: PgPool) {
    super::super::isolated(&pool).await;
    let database = format!("\"{}\"", pool.connect_options().get_database().unwrap());
    execute(
        &pool,
        &format!("REVOKE CONNECT, TEMPORARY ON DATABASE {database} FROM PUBLIC"),
    )
    .await;
    let owner: String = sqlx::query_scalar("SELECT current_user::text")
        .fetch_one(&pool)
        .await
        .unwrap();
    let reader = format!("anima_test_{}_reader", Uuid::now_v7().simple());
    let replaced = Uuid::now_v7();
    let closed = restore_check(&pool, &[&reader], replaced).await;
    assert!(closed.is_empty(), "{closed:?}");
    // An archive taken while the store was held restores as held, with the old epoch.
    let old = restore_check(&pool, &[], epoch(&pool).await).await;
    assert_eq!(codes(&old), ["epoch_not_replaced"]);
    for (change, refusals) in CASES {
        let change = change
            .replace("{reader}", &reader)
            .replace("{owner}", &owner)
            .replace("{database}", &database);
        let mut changed = pool.begin().await.unwrap();
        sqlx::raw_sql(&change).execute(&mut *changed).await.unwrap();
        let found = restore_check(&mut *changed, &[&reader], replaced).await;
        changed.rollback().await.unwrap();
        assert_eq!(codes(&found), refusals, "{change}: {found:?}");
    }
}
