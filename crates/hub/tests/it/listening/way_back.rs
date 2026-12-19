//! The way back of a hub update (ROL-070, R-NEW-u30): `anima-hub migrate` of this release on a
//! database that a newer release migrated. The newer release is each migration of this program and
//! more, run by the store function that the `migrate` of the program runs; the older release is
//! the program itself, which holds fewer migrations.

use std::borrow::Cow;

use anima_hub::{
    MIGRATIONS,
    fleet::rollout::{ledger::NOT_COMPATIBLE, store},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use sqlx::{
    Connection as _, PgPool,
    migrate::{Migration, MigrationType, Migrator},
};

use super::{
    bundled::serve,
    finished,
    served::{runtime_login, url_as},
    spawn,
};

/// Two migrations of a newer release that only add (ROL-034). One has a number below the newest of
/// this release: migrations do not come in the order of their numbers (0940 came after 2226).
const NEWER: [(i64, &str); 2] = [
    (5, "CREATE TABLE public.u30_newer_low (id bigint)"),
    (
        4000,
        "ALTER TABLE rollout.setting ADD COLUMN u30_newer text NULL",
    ),
];

/// The migrations of a newer release: each of this program and `more`.
fn newer_release(more: &[(i64, &'static str)]) -> Migrator {
    let mut migrations: Vec<Migration> = MIGRATIONS.iter().cloned().collect();
    migrations.extend(more.iter().map(|&(version, sql)| {
        Migration::new(
            version,
            Cow::Borrowed("newer release"),
            MigrationType::Simple,
            Cow::Borrowed(sql),
            false,
        )
    }));
    migrations.sort_by_key(|one| one.version);
    Migrator {
        migrations: Cow::Owned(migrations),
        ..Migrator::DEFAULT
    }
}

/// The files that this release runs with on the database of `pool`.
struct Installation {
    folder: tempfile::TempDir,
    database: String,
}

impl Installation {
    fn new(pool: &PgPool) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let database = pool.connect_options().get_database().unwrap().to_owned();
        std::fs::write(
            folder.path().join("owner"),
            crate::start::url_for(&database),
        )
        .unwrap();
        std::fs::write(folder.path().join("key"), STANDARD.encode([5_u8; 32])).unwrap();
        Self { folder, database }
    }

    fn path(&self, name: &str) -> String {
        self.folder.path().join(name).to_str().unwrap().to_owned()
    }

    /// `anima-hub migrate` of this release, as the owner role.
    fn migrate(&self) -> (bool, String) {
        let owner = self.path("owner");
        finished(spawn(&["migrate"], &[("ANIMA_DATABASE_URL_FILE", &owner)]))
    }

    /// This release serves as a hub login and answers `anima-hub health`.
    async fn serves(&self, pool: &PgPool) {
        let role = runtime_login(pool).await;
        std::fs::write(self.path("hub"), url_as(&role, &self.database)).unwrap();
        let (hub, address) = serve(&[
            ("ANIMA_DATABASE_URL_FILE", &self.path("hub")),
            ("ANIMA_KEY_FILE", &self.path("key")),
            ("ANIMA_LISTEN", "127.0.0.1:0"),
        ]);
        let listen = address.to_string();
        let (healthy, stderr) = finished(spawn(&["health"], &[("ANIMA_LISTEN", &listen)]));
        assert!(healthy, "{stderr}");
        drop(hub);
    }
}

/// The newer release migrates the database, as its `migrate` does, on a session of its own that
/// ends with it: sqlx keeps its migration lock when a migration fails, and the process of a
/// `migrate` that fails ends, which frees the lock.
async fn newer_migrates(pool: &PgPool, more: &[(i64, &'static str)]) -> Result<(), String> {
    let mut db = pool.acquire().await.unwrap().detach();
    let migrator = newer_release(more);
    let migrated = store::migrate(&mut db, &migrator, &[], Some("9.9.9")).await;
    db.close().await.unwrap();
    migrated.map_err(|error| error.to_string())
}

async fn ledger(pool: &PgPool) -> Vec<(i64, bool)> {
    sqlx::query_as("SELECT version, success FROM public._sqlx_migrations ORDER BY version")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// The update and its way back: this release installs, the newer release migrates, and this
/// release migrates again and starts.
#[sqlx::test(migrations = false)]
async fn rol_070_an_older_migrate_keeps_the_rows_of_a_newer_release_and_the_hub_starts(
    pool: PgPool,
) {
    let older = Installation::new(&pool);
    let (installed, stderr) = older.migrate();
    assert!(installed, "{stderr}");
    newer_migrates(&pool, &NEWER).await.unwrap();
    let rows = ledger(&pool).await;
    assert!(NEWER.iter().all(|(v, _)| rows.contains(&(*v, true))));

    let (back, stderr) = older.migrate();
    assert!(back, "{stderr}");
    assert_eq!(ledger(&pool).await, rows, "the way back applied nothing");
    older.serves(&pool).await;
}

/// The program writes the names in its own `migrate`: one for each migration that is not an
/// exception of ROL-036, and no second one when it runs again.
#[sqlx::test(migrations = false)]
async fn rol_070_migrate_names_each_compatible_migration_of_its_release_once(pool: PgPool) {
    let older = Installation::new(&pool);
    for _ in 0..2 {
        let (migrated, stderr) = older.migrate();
        assert!(migrated, "{stderr}");
    }
    let named: Vec<(i64, Vec<u8>)> = sqlx::query_as(
        "SELECT version, checksum FROM public.anima_compatible_migrations ORDER BY version",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let expected: Vec<(i64, Vec<u8>)> = MIGRATIONS
        .iter()
        .filter(|one| !NOT_COMPATIBLE.contains(&one.version))
        .map(|one| (one.version, one.checksum.to_vec()))
        .collect();
    assert_eq!(named, expected);
}

/// A newer migration that fails leaves the migrations before it applied and named, so the way
/// back still works: the names are written before the migrations run.
#[sqlx::test(migrations = false)]
async fn rol_070_a_failed_update_leaves_its_applied_rows_named(pool: PgPool) {
    let older = Installation::new(&pool);
    let (installed, stderr) = older.migrate();
    assert!(installed, "{stderr}");
    let failing = [NEWER[0], NEWER[1], (4001, "SELECT 1 / 0")];
    assert!(newer_migrates(&pool, &failing).await.is_err());
    let rows = ledger(&pool).await;
    assert!(rows.contains(&(4000, true)) && !rows.iter().any(|(v, _)| *v == 4001));

    let (back, stderr) = older.migrate();
    assert!(back, "{stderr}");
}

/// Each row that no newer release names as it is: a row of a release that did not name it, a
/// checksum that differs, a failed row, and a database with no table of names.
#[sqlx::test(migrations = false)]
async fn rol_070_an_older_migrate_refuses_each_row_that_is_not_named_as_it_is(pool: PgPool) {
    let older = Installation::new(&pool);
    let (installed, stderr) = older.migrate();
    assert!(installed, "{stderr}");
    newer_migrates(&pool, &NEWER).await.unwrap();
    // A release that does not name 4001: it runs its migrations and writes no name.
    let unnamed = [
        NEWER[0],
        NEWER[1],
        (4001, "CREATE TABLE public.u30_unnamed (id bigint)"),
    ];
    newer_release(&unnamed).run(&pool).await.unwrap();
    let cases = [
        (
            "SELECT 1",
            "migration 4001 ",
            "DELETE FROM _sqlx_migrations WHERE version = 4001",
        ),
        (
            "UPDATE public.anima_compatible_migrations SET checksum = '\\x00' WHERE version = 4000",
            "migration 4000 ",
            "UPDATE public.anima_compatible_migrations SET checksum = \
             (SELECT checksum FROM _sqlx_migrations WHERE version = 4000) WHERE version = 4000",
        ),
        (
            "UPDATE _sqlx_migrations SET success = false WHERE version = 4000",
            "migration 4000 ",
            "UPDATE _sqlx_migrations SET success = true WHERE version = 4000",
        ),
        (
            "DROP TABLE public.anima_compatible_migrations",
            "migration 5 ",
            "SELECT 1",
        ),
    ];
    for (change, named, restore) in cases {
        sqlx::query(change).execute(&pool).await.unwrap();
        let before = ledger(&pool).await;
        let (migrated, stderr) = older.migrate();
        assert!(!migrated, "{change}: {stderr}");
        assert!(
            stderr.contains(named) && stderr.contains("ROL-070"),
            "{change}: {stderr}"
        );
        assert!(
            !stderr.contains("postgres") && !stderr.contains("SELECT"),
            "{stderr}"
        );
        assert_eq!(
            ledger(&pool).await,
            before,
            "{change}: a refused migrate applied nothing"
        );
        sqlx::query(restore).execute(&pool).await.unwrap();
    }
}
