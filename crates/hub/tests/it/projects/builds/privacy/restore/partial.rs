//! A5f. The store restored alone into an installed database inherits migration 0001's
//! default grants or loses row security or revocations. The hub's start check accepts each
//! case, so the restore check must refuse it before any reopening.

use anima_hub::fleet::events::check_runtime_role;
use sqlx::PgPool;

use super::cluster::{Site, codes, dump, epoch, execute, pool_as, restore, restore_check};

/// `pg_restore` options, the refusal codes and the continuity rows that the hub login can read.
/// Each also keeps the old epoch.
const CASES: [(&[&str], &[&str], i64); 3] = [
    (
        &["--schema=private_builds"],
        &["epoch_not_replaced", "non_owner_privilege"],
        0,
    ),
    (
        &[
            "--schema=private_builds",
            "--table=continuity",
            "--table=consumed",
        ],
        &[
            "epoch_not_replaced",
            "missing_table",
            "non_owner_privilege",
            "row_security_off",
        ],
        1,
    ),
    (
        &["--schema=private_builds", "--no-privileges"],
        &[
            "epoch_not_replaced",
            "non_owner_privilege",
            "owner_can_rewrite",
        ],
        0,
    ),
];

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5f_restoring_the_store_alone_fails_the_restore_check(pool: PgPool) {
    let site = Site::new(&pool).await;
    super::super::isolated(&pool).await;
    let old = epoch(&pool).await;
    let archive = site.file("store.dump");
    assert!(dump(None, &site.source, &archive, &[]).status.success());
    let installed = installed(&pool, &site).await;
    let missing = restore_check(&installed, &[&site.hub], old).await;
    assert_eq!(
        codes(&missing),
        ["missing_store", "missing_table"],
        "{missing:?}"
    );
    let reader = pool_as(Some(&site.hub), &site.restored).await;
    for (args, refusals, visible) in CASES {
        // As an operator would recreate the schema before restoring its tables.
        execute(&installed, "CREATE SCHEMA private_builds").await;
        let restored = restore(&site.restored, &archive, args).output().unwrap();
        assert!(restored.status.success(), "{args:?}: {restored:?}");
        let found = restore_check(&installed, &[&site.hub], old).await;
        assert_eq!(codes(&found), refusals, "{args:?}: {found:?}");
        check_runtime_role(&reader).await.unwrap();
        let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM private_builds.continuity")
            .fetch_one(&reader)
            .await
            .unwrap();
        assert_eq!(rows, visible, "{args:?}");
        execute(&installed, "DROP SCHEMA private_builds CASCADE").await;
    }
    reader.close().await;
    installed.close().await;
    site.remove(&pool).await;
}

/// Everything but the store, open to runtime logins, as a running installation is.
async fn installed(pool: &PgPool, site: &Site) -> PgPool {
    let installed = site.create_restored(pool).await;
    let rest = restore(
        &site.restored,
        &site.file("store.dump"),
        &["--exclude-schema=private_builds"],
    )
    .output()
    .unwrap();
    assert!(rest.status.success(), "{rest:?}");
    let database = &site.restored;
    // The exclusion still restores the empty schema itself, so the installation has none.
    execute(
        &installed,
        &format!(
            "DROP SCHEMA private_builds; GRANT CONNECT ON DATABASE {database} TO anima_runtime"
        ),
    )
    .await;
    installed
}
