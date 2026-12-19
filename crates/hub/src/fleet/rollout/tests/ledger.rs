//! The way back of a hub update (ROL-070, R-NEW-u30): an older `migrate` keeps a ledger row that it
//! does not hold only when a newer release named it as compatible with the same checksum, and a
//! release names each of its migrations but the exceptions of ROL-036. The last tests need
//! PostgreSQL.

use std::borrow::Cow;

use proptest::prelude::*;
use sqlx::{
    PgPool,
    migrate::{Migration, MigrationType, Migrator},
};

use crate::{
    MIGRATIONS,
    fleet::rollout::{
        ledger::{Applied, Compatible, NOT_COMPATIBLE, Refusal, compatible, staying},
        store,
    },
};

fn applied(version: i64, checksum: u8) -> Applied {
    Applied {
        version,
        success: true,
        checksum: vec![checksum; 48],
    }
}

fn named(version: i64, checksum: u8) -> Compatible {
    Compatible {
        version,
        checksum: vec![checksum; 48],
    }
}

#[test]
fn rol_070_a_row_named_with_the_same_checksum_stays() {
    let unknown = [applied(4000, 7), applied(5, 8)];
    let table = [named(5, 8), named(4000, 7), named(4001, 9)];
    assert_eq!(staying(&unknown, Some(&table)), Ok(vec![4000, 5]));
}

#[test]
fn rol_070_a_row_that_the_table_does_not_name_is_refused() {
    let unknown = [applied(4000, 7), applied(4001, 7)];
    let table = [named(4000, 7)];
    assert_eq!(
        staying(&unknown, Some(&table)),
        Err(Refusal::NotNamed(4001))
    );
}

#[test]
fn rol_070_a_row_of_another_checksum_is_refused() {
    let table = [named(4000, 7)];
    assert_eq!(
        staying(&[applied(4000, 6)], Some(&table)),
        Err(Refusal::OtherChecksum(4000))
    );
}

#[test]
fn rol_070_a_failed_row_is_refused_also_when_it_is_named() {
    let failed = Applied {
        success: false,
        ..applied(4000, 7)
    };
    let table = [named(4000, 7)];
    assert_eq!(staying(&[failed], Some(&table)), Err(Refusal::Failed(4000)));
}

#[test]
fn rol_070_a_row_on_a_database_with_no_table_of_names_is_refused() {
    assert_eq!(
        staying(&[applied(4000, 7)], None),
        Err(Refusal::NoCompatibleTable(4000))
    );
}

#[test]
fn rol_070_with_no_unknown_row_nothing_stays_and_nothing_is_read() {
    assert_eq!(staying(&[], None), Ok(Vec::new()));
}

#[test]
fn rol_070_a_refusal_names_the_version_and_no_sql() {
    let text = Refusal::NotNamed(4001).to_string();
    assert!(text.contains("4001") && text.contains("ROL-070"), "{text}");
    assert!(!text.to_lowercase().contains("select"), "{text}");
}

fn migration(version: i64, sql: &'static str) -> Migration {
    Migration::new(
        version,
        Cow::Borrowed("test"),
        MigrationType::Simple,
        Cow::Borrowed(sql),
        false,
    )
}

#[test]
fn rol_034_rol_036_a_release_names_each_migration_but_the_exceptions() {
    let own = [
        migration(1, "select 1"),
        migration(NOT_COMPATIBLE[0], "select 2"),
        migration(3303, "select 3"),
    ];
    let names = compatible(&own);
    let expected: Vec<Compatible> = [&own[0], &own[2]]
        .iter()
        .map(|one| Compatible {
            version: one.version,
            checksum: one.checksum.to_vec(),
        })
        .collect();
    assert_eq!(names, expected);
}

proptest! {
    /// Whatever the ledger and the table hold, a row stays only when it succeeded and the table
    /// names it with its checksum, and a refusal names a row of the ledger.
    #[test]
    fn rol_070_only_named_rows_of_the_same_checksum_stay(
        rows in proptest::collection::btree_map(1_i64..40, (any::<bool>(), 0_u8..3), 0..8),
        names in proptest::collection::btree_map(1_i64..40, 0_u8..3, 0..8),
        table in any::<bool>(),
    ) {
        let unknown: Vec<Applied> = rows
            .iter()
            .map(|(version, (success, checksum))| Applied {
                success: *success,
                ..applied(*version, *checksum)
            })
            .collect();
        let named_rows: Vec<Compatible> =
            names.iter().map(|(version, checksum)| named(*version, *checksum)).collect();
        let fits = |row: &Applied| {
            table && row.success && names.get(&row.version) == Some(&row.checksum[0])
        };
        match staying(&unknown, table.then_some(named_rows.as_slice())) {
            Ok(kept) => {
                prop_assert!(unknown.iter().all(fits));
                prop_assert_eq!(kept, unknown.iter().map(|row| row.version).collect::<Vec<_>>());
            }
            Err(refusal) => {
                let first = unknown.iter().find(|row| !fits(row)).map(|row| row.version);
                let refused = match refusal {
                    Refusal::Failed(v)
                    | Refusal::NoCompatibleTable(v)
                    | Refusal::NotNamed(v)
                    | Refusal::OtherChecksum(v) => v,
                };
                prop_assert_eq!(Some(refused), first);
            }
        }
    }
}

async fn names_in(pool: &PgPool) -> Vec<(i64, Vec<u8>)> {
    sqlx::query_as(
        "SELECT version, checksum FROM public.anima_compatible_migrations ORDER BY version",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn rol_070_migrate_names_each_compatible_migration_once_with_its_checksum(pool: PgPool) {
    let mut db = pool.acquire().await.unwrap();
    for _ in 0..2 {
        store::migrate(&mut db, &MIGRATIONS, &[], Some("0.9.0"))
            .await
            .unwrap();
    }
    let expected: Vec<(i64, Vec<u8>)> = MIGRATIONS
        .iter()
        .filter(|one| !NOT_COMPATIBLE.contains(&one.version))
        .map(|one| (one.version, one.checksum.to_vec()))
        .collect();
    assert_eq!(names_in(&pool).await, expected);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn rol_070_migrate_corrects_a_name_of_another_checksum(pool: PgPool) {
    let mut db = pool.acquire().await.unwrap();
    store::migrate(&mut db, &MIGRATIONS, &[], None)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE public.anima_compatible_migrations SET checksum = '\\x00' WHERE version = 3303",
    )
    .execute(&pool)
    .await
    .unwrap();
    store::migrate(&mut db, &MIGRATIONS, &[], None)
        .await
        .unwrap();
    let own = MIGRATIONS.iter().find(|one| one.version == 3303).unwrap();
    let names = names_in(&pool).await;
    assert!(names.contains(&(3303, own.checksum.to_vec())));
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn rol_070_compatible_of_reads_only_the_asked_versions_and_sees_a_missing_table(
    pool: PgPool,
) {
    let mut db = pool.acquire().await.unwrap();
    store::migrate(&mut db, &MIGRATIONS, &[], None)
        .await
        .unwrap();
    let read = store::compatible_of(&mut db, &[3303, 1134, 9_999])
        .await
        .unwrap();
    let own = MIGRATIONS.iter().find(|one| one.version == 3303).unwrap();
    assert_eq!(read, Some(vec![named_of(own)]));
    sqlx::query("DROP TABLE public.anima_compatible_migrations")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(store::compatible_of(&mut db, &[3303]).await.unwrap(), None);
}

fn named_of(own: &Migration) -> Compatible {
    Compatible {
        version: own.version,
        checksum: own.checksum.to_vec(),
    }
}

/// K2 "Roles": a name lets an older migrate keep a row, so the hub login cannot read or write one.
#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn rol_070_r_016_the_runtime_role_cannot_name_a_compatible_migration(pool: PgPool) {
    for statement in [
        "SELECT version FROM public.anima_compatible_migrations",
        "INSERT INTO public.anima_compatible_migrations (version, checksum) VALUES (4000, '\\x00')",
        "DELETE FROM public.anima_compatible_migrations",
    ] {
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE anima_runtime")
            .execute(&mut *tx)
            .await
            .unwrap();
        let refused = sqlx::query(statement).execute(&mut *tx).await.unwrap_err();
        let error = refused.into_database_error().unwrap();
        assert_eq!(
            error.code().as_deref(),
            Some("42501"),
            "{statement}: {error}"
        );
    }
}

/// The migrator of a newer release refuses nothing that it holds: with no unknown row the store
/// runs `own` as it is, so a missing migration is still refused (sqlx `VersionMissing`).
#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn rol_070_with_no_newer_row_a_missing_migration_is_still_refused(pool: PgPool) {
    let fewer = Migrator {
        migrations: Cow::Owned(
            MIGRATIONS
                .iter()
                .filter(|one| one.version != 3303)
                .cloned()
                .collect(),
        ),
        ..Migrator::DEFAULT
    };
    let mut db = pool.acquire().await.unwrap();
    let refused = store::migrate(&mut db, &fewer, &[], None).await;
    assert!(
        matches!(
            refused,
            Err(sqlx::migrate::MigrateError::VersionMissing(3303))
        ),
        "{refused:?}"
    );
}
