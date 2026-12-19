//! The throwaway cluster as a restore meets it: login roles, a second database and the
//! PostgreSQL 17 dump and restore programs (A5f, R-009). Every name is unique to one test.

use std::{
    borrow::Cow,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    str::FromStr as _,
    time::{Duration, Instant},
};

use sqlx::{
    Connection as _, PgConnection, PgExecutor, PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use uuid::Uuid;

use crate::{listening::postgres_folder, start::url_for};

const RESTORE_CHECK: &str = include_str!("../../../../../fixtures/private_restore_check.sql");
const FENCE_CHECK: &str = include_str!("../../../../../fixtures/private_fence_check.sql");

/// The old database, its restore destination, two runtime logins and a private folder.
pub struct Site {
    pub source: String,
    pub restored: String,
    pub hub: String,
    pub check: String,
    folder: tempfile::TempDir,
}

impl Site {
    pub async fn new(pool: &PgPool) -> Self {
        // A test database name has 63 characters in both cases, so the destination gets its own.
        let source = pool.connect_options().get_database().unwrap().to_owned();
        Self {
            restored: format!("anima_test_{}_restored", Uuid::now_v7().simple()),
            source,
            hub: login(pool, "hub").await,
            check: login(pool, "check").await,
            folder: tempfile::tempdir().unwrap(),
        }
    }

    /// The old database as an SQL identifier.
    pub fn quoted_source(&self) -> String {
        format!("\"{}\"", self.source)
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    /// The destination admits only its owner: no CONNECT or TEMPORARY for PUBLIC.
    pub async fn create_restored(&self, pool: &PgPool) -> PgPool {
        let name = &self.restored;
        execute(pool, &format!("CREATE DATABASE {name} TEMPLATE template0")).await;
        execute(
            pool,
            &format!("REVOKE CONNECT, TEMPORARY ON DATABASE {name} FROM PUBLIC"),
        )
        .await;
        pool_as(None, name).await
    }

    pub async fn remove(self, pool: &PgPool) {
        let restored = &self.restored;
        execute(pool, &format!("DROP DATABASE {restored} WITH (FORCE)")).await;
        for role in [&self.hub, &self.check] {
            execute(pool, &format!("DROP ROLE IF EXISTS {role}")).await;
        }
    }
}

/// A LOGIN role in `anima_runtime`, as a deployment's hub login is (R-016).
async fn login(pool: &PgPool, purpose: &str) -> String {
    let role = format!("anima_test_{}_{purpose}", Uuid::now_v7().simple());
    execute(
        pool,
        &format!("CREATE ROLE {role} LOGIN PASSWORD '{role}' IN ROLE anima_runtime"),
    )
    .await;
    role
}

pub async fn execute(pool: &PgPool, statements: &str) {
    sqlx::raw_sql(statements).execute(pool).await.unwrap();
}

/// The test superuser for `None`, which owns every database it creates.
pub fn options(role: Option<&str>, database: &str) -> PgConnectOptions {
    let options = PgConnectOptions::from_str(&url_for(database)).unwrap();
    match role {
        Some(role) => options.username(role).password(role),
        None => options,
    }
}

pub async fn pool_as(role: Option<&str>, database: &str) -> PgPool {
    PgPoolOptions::new()
        .max_connections(2)
        .connect_with(options(role, database))
        .await
        .unwrap()
}

pub fn code(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(sqlx::error::DatabaseError::code)
        .map(Cow::into_owned)
}

/// PostgreSQL refuses the session before any statement: no CONNECT privilege (42501).
pub async fn refused(role: &str, database: &str) {
    let error = PgConnection::connect_with(&options(Some(role), database))
        .await
        .unwrap_err();
    assert_eq!(code(&error).as_deref(), Some("42501"), "{role}: {error}");
}

/// Wait up to 30 seconds for `condition`, a query of one boolean, to hold.
pub async fn eventually(pool: &PgPool, condition: &str) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while !sqlx::query_scalar::<_, bool>(condition)
        .fetch_one(pool)
        .await
        .unwrap()
    {
        assert!(Instant::now() < deadline, "not in time: {condition}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// The candidate restore check as the owner runs it, with the epoch of the old database:
/// code and object of each refusal.
pub async fn restore_check<'c>(
    db: impl PgExecutor<'c>,
    admitted: &[&str],
    old: Uuid,
) -> Vec<(String, String)> {
    sqlx::query_as(RESTORE_CHECK)
        .bind(admitted)
        .bind(old)
        .fetch_all(db)
        .await
        .unwrap()
}

/// The epoch of the store, read by the owner.
pub async fn epoch(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("SELECT epoch FROM private_builds.continuity")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The candidate fence check on the old database.
pub async fn fence_check(pool: &PgPool) -> Vec<(String, String)> {
    sqlx::query_as(FENCE_CHECK).fetch_all(pool).await.unwrap()
}

pub async fn fenced(pool: &PgPool) {
    eventually(pool, &format!("SELECT NOT EXISTS ({FENCE_CHECK})")).await;
}

/// The distinct codes, in the order the checks return them.
pub fn codes(refusals: &[(String, String)]) -> Vec<&str> {
    let mut codes: Vec<&str> = refusals.iter().map(|(code, _)| code.as_str()).collect();
    codes.dedup();
    codes
}

/// A custom-format archive of `database`, by its owner for `None`.
pub fn dump(role: Option<&str>, database: &str, file: &Path, args: &[&str]) -> Output {
    program("pg_dump", role, database)
        .args(["--format=custom", "--file"])
        .arg(file)
        .args(args)
        .output()
        .unwrap()
}

/// One transaction by the owner, stopped at the first error, as `deploy/backup/restore.sh` runs.
pub fn restore(database: &str, file: &Path, args: &[&str]) -> Command {
    let mut command = program("pg_restore", None, database);
    command
        .args(["--exit-on-error", "--single-transaction"])
        .args(args)
        .arg(file);
    command
}

/// A program of the PostgreSQL 17 install with no inherited environment. With no `HOME`, libpq
/// still finds a password, service or system file, so each points where no file can be, as
/// the sealed command of `anima-database` does.
fn program(name: &str, role: Option<&str>, database: &str) -> Command {
    let options = options(role, database);
    let host = options.get_socket().map_or_else(
        || options.get_host().to_owned(),
        |socket| socket.display().to_string(),
    );
    let mut command = Command::new(postgres_folder().join("bin").join(name));
    command
        .env_clear()
        .env("LC_ALL", "C")
        .env("TZ", "UTC")
        .env("PGPASSFILE", "/dev/null/none")
        .env("PGSERVICEFILE", "/dev/null/none")
        .env("PGSYSCONFDIR", "/dev/null")
        .arg(format!(
            "--dbname=host='{host}' port={} dbname='{database}' user='{}'",
            options.get_port(),
            options.get_username()
        ))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(role) = role {
        command.env("PGPASSWORD", role);
    }
    command
}
