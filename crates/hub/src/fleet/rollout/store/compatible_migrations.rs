//! `public.anima_compatible_migrations` (K2 0941): the migrations of each release that obey
//! ROL-034, which the `migrate` of an older release reads on the way back (ROL-070). Only the
//! owner role reads and writes it, as the ledger `public._sqlx_migrations` beside it.

use sqlx::{
    PgConnection,
    migrate::{MigrateError, Migrator},
};

use super::super::ledger::{Compatible, compatible};

/// The rows that name one of `versions`, or `None` when the database has no table of compatible
/// migrations: a release before ROL-070 migrated it, or it is not a database of the hub.
///
/// # Errors
///
/// The database failed.
pub async fn compatible_of(
    db: &mut PgConnection,
    versions: &[i64],
) -> Result<Option<Vec<Compatible>>, sqlx::Error> {
    if !has_table(db).await? {
        return Ok(None);
    }
    let rows: Vec<(i64, Vec<u8>)> = sqlx::query_as(
        "SELECT version, checksum FROM public.anima_compatible_migrations \
         WHERE version = ANY($1) ORDER BY version",
    )
    .bind(versions)
    .fetch_all(db)
    .await?;
    let named = rows
        .into_iter()
        .map(|(version, checksum)| Compatible { version, checksum })
        .collect();
    Ok(Some(named))
}

/// Runs each migration of `own` that the database has not applied, and names each migration of
/// `own` that obeys ROL-034, by `release`. `newer` are the ledger rows of newer releases that `own`
/// does not hold and that `ledger::staying` kept: the migrator ignores missing migrations only
/// when there is one.
///
/// The names are written before the migrations when the table is there, and again after them.
/// sqlx commits each migration on its own, so a migration that fails, or a crash between two,
/// leaves each applied migration named; a name of a migration that did not run is never read,
/// because the table is read only for a row of the ledger. Writing them again adds no row.
///
/// # Errors
///
/// A migration or the database failed.
pub async fn migrate(
    db: &mut PgConnection,
    own: &Migrator,
    newer: &[i64],
    release: Option<&str>,
) -> Result<(), MigrateError> {
    let named = compatible(own.iter());
    if has_table(db).await? {
        keep(db, &named, release).await?;
    }
    if newer.is_empty() {
        own.run(&mut *db).await?;
    } else {
        ignoring_missing(own).run(&mut *db).await?;
    }
    keep(db, &named, release).await?;
    Ok(())
}

/// `own`, but it does not refuse an applied migration that it does not hold.
fn ignoring_missing(own: &Migrator) -> Migrator {
    // sqlx has no constructor from a list of migrations: its fields are public for `migrate!`.
    Migrator {
        migrations: own.migrations.clone(),
        ignore_missing: true,
        locking: own.locking,
        no_tx: own.no_tx,
    }
}

async fn has_table(db: &mut PgConnection) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT to_regclass('public.anima_compatible_migrations') IS NOT NULL")
        .fetch_one(db)
        .await
}

/// One row for each of `named`; a row of another checksum takes the one of `named`.
async fn keep(
    db: &mut PgConnection,
    named: &[Compatible],
    release: Option<&str>,
) -> Result<(), sqlx::Error> {
    let versions: Vec<i64> = named.iter().map(|one| one.version).collect();
    let checksums: Vec<&[u8]> = named.iter().map(|one| one.checksum.as_slice()).collect();
    sqlx::query(
        "INSERT INTO public.anima_compatible_migrations AS named (version, checksum, release) \
         SELECT version, checksum, $3::text FROM unnest($1::bigint[], $2::bytea[]) \
             AS own (version, checksum) \
         ON CONFLICT (version) DO UPDATE SET checksum = excluded.checksum, \
             release = excluded.release \
         WHERE named.checksum <> excluded.checksum",
    )
    .bind(versions)
    .bind(checksums)
    .bind(release)
    .execute(db)
    .await?;
    Ok(())
}
