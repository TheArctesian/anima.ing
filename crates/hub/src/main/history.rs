//! ROL-036. Only a fresh database or a compatible installation can migrate unattended.
use super::{Config, StartError, connect};
use anima_hub::MIGRATIONS;
use futures_util::TryStreamExt;
use sha2::{Digest, Sha256};
use sqlx::{Connection, PgConnection, migrate::Migrate};
use std::{
    io::{self, BufRead, IsTerminal, Read},
    time::{Duration, Instant},
};

const BACK: i64 = 1134;

fn require(ok: bool) -> Result<(), StartError> {
    if ok {
        Ok(())
    } else {
        Err(StartError::HistoryHold)
    }
}

// The restricted runtime cannot read the owner ledger. Check the actual constraint
// before startup can write anything, even if someone skipped the owner command.
pub(super) async fn require_schema(db: &mut PgConnection) -> Result<(), StartError> {
    require(
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT FROM pg_catalog.pg_constraint
          WHERE conrelid = to_regclass('jobs.application_history_work')
            AND conname = 'application_history_work_kind_check'
            AND contype = 'c' AND convalidated
            AND pg_get_constraintdef(oid) = $1)",
        )
        .bind("CHECK ((kind = ANY (ARRAY['install'::text, 'update'::text, 'remove'::text, 'back'::text])))")
        .fetch_one(db)
        .await?,
    )
}

enum State {
    Fresh,
    Ready,
    Pending(String),
}

async fn inspect(db: &mut PgConnection) -> Result<State, StartError> {
    let ledger: bool = sqlx::query_scalar(
        "SELECT to_regclass('public._sqlx_migrations') IS NOT NULL
         AND to_regclass('_sqlx_migrations') = to_regclass('public._sqlx_migrations')",
    )
    .fetch_one(&mut *db)
    .await?;
    if !ledger {
        require(
            sqlx::query_scalar(
                "SELECT NOT EXISTS (SELECT FROM pg_catalog.pg_namespace
                WHERE nspname !~ '^pg_' AND nspname NOT IN ('public','information_schema'))
             AND NOT EXISTS (SELECT FROM pg_catalog.pg_class
                WHERE relnamespace = 'public'::regnamespace)",
            )
            .fetch_one(db)
            .await?,
        )?;
        return Ok(State::Fresh);
    }
    let rows: Vec<(i64, bool, Vec<u8>)> = sqlx::query_as(
        "SELECT version, success, checksum FROM public._sqlx_migrations ORDER BY version",
    )
    .fetch_all(&mut *db)
    .await?;
    require(!rows.is_empty())?;
    let mut hash = Sha256::new();
    for migration in MIGRATIONS.iter() {
        hash.update(migration.version.to_be_bytes());
        hash.update(&migration.checksum);
    }
    let current = rows.iter().any(|row| row.0 == BACK);
    // The first H128 release already includes the out-of-order device migrations.
    // Later migrations may still be pending on a compatible installation.
    if current {
        require(
            MIGRATIONS
                .iter()
                .filter(|m| m.version <= 2226)
                .all(|m| rows.iter().any(|row| row.0 == m.version)),
        )?;
    }
    for (version, success, checksum) in rows {
        require(
            success
                && MIGRATIONS
                    .iter()
                    .any(|m| m.version == version && *m.checksum == checksum),
        )?;
        hash.update(version.to_be_bytes());
        hash.update(checksum);
    }
    if current {
        require_schema(db).await?;
        return Ok(State::Ready);
    }
    Ok(State::Pending(format!("{:x}", hash.finalize())))
}

async fn isolated(db: &mut PgConnection) -> Result<(), StartError> {
    sqlx::query("SELECT pg_catalog.pg_stat_clear_snapshot()")
        .execute(&mut *db)
        .await?;
    require(sqlx::query_scalar(
        "SELECT NOT EXISTS (SELECT FROM pg_catalog.pg_stat_activity
            WHERE datname = current_database() AND pid <> pg_backend_pid()
              AND backend_type IS DISTINCT FROM 'autovacuum worker')
         AND NOT EXISTS (SELECT FROM pg_catalog.pg_prepared_xacts WHERE database = current_database())",
    ).fetch_one(db).await?)
}

async fn evidence(db: &mut PgConnection) -> Result<(String, u64), StartError> {
    let mut hash = Sha256::new();
    let mut count = 0;
    let mut records = sqlx::query_as::<_, (bool, String)>(
        "SELECT state IN ('done','failed','stopped'), encode(sha256(convert_to(row_to_json(j)::text, 'UTF8')), 'hex')
         FROM jobs.jobs j WHERE work_type = 'application_back' ORDER BY id",
    )
    .fetch(db);
    while let Some((settled, digest)) = records.try_next().await? {
        require(settled)?;
        hash.update(digest);
        count += 1;
    }
    Ok((format!("{:x}", hash.finalize()), count))
}

fn confirm(database: &str, ledger: &str, receipts: &(String, u64)) -> Result<Instant, StartError> {
    let input = io::stdin();
    require(input.is_terminal() && io::stderr().is_terminal())?;
    let challenge = format!("ROL-036 {}", uuid::Uuid::new_v4());
    eprintln!(
        "Target {database:?}\nMigration set {ledger}\nRollback records {} digest {}",
        receipts.1, receipts.0
    );
    eprintln!(
        "Confirm independent review of this target, ledger, compatible recovery build, old login and supervisor fencing, and machine reconciliation including orphans. Keep service closed until separately approved. To proceed within two minutes type {challenge}"
    );
    let started = Instant::now();
    let mut reply = String::new();
    input
        .lock()
        .take(96)
        .read_line(&mut reply)
        .map_err(|_| StartError::HistoryHold)?;
    require(reply.trim_end() == challenge && started.elapsed() < Duration::from_secs(120))?;
    Ok(started)
}

// Keep SQLx on this session and hold the job lock until the migration commits.
// External fencing remains mandatory. PostgreSQL cannot see a stopped supervisor.
pub(super) async fn migrate(config: &Config, review: bool) -> Result<(), StartError> {
    let pool = connect(config).await?;
    let mut db = pool.acquire().await?;
    sqlx::query("SET lock_timeout = '5s'")
        .execute(&mut *db)
        .await?;
    db.lock().await?;
    match (inspect(&mut db).await?, review) {
        (State::Fresh | State::Ready, false) => MIGRATIONS.run(&mut *db).await?,
        (State::Pending(ledger), true) => {
            isolated(&mut db).await?;
            let target: String = sqlx::query_scalar(
                "SELECT concat(datname, ' oid ', oid, ' session ', pg_backend_pid())
                 FROM pg_database WHERE datname = current_database()",
            )
            .fetch_one(&mut *db)
            .await?;
            let receipts = evidence(&mut db).await?;
            sqlx::query("SET idle_session_timeout = '125s'")
                .execute(&mut *db)
                .await?;
            let started = confirm(&target, &ledger, &receipts)?;
            let mut tx = db.begin().await?;
            sqlx::query(
                "LOCK TABLE public._sqlx_migrations, jobs.jobs IN ACCESS EXCLUSIVE MODE NOWAIT",
            )
            .execute(&mut *tx)
            .await?;
            isolated(&mut tx).await?;
            require(matches!(inspect(&mut tx).await?, State::Pending(now) if now == ledger))?;
            require(
                evidence(&mut tx).await? == receipts
                    && started.elapsed() < Duration::from_secs(120),
            )?;
            MIGRATIONS.run(&mut *tx).await?;
            require_schema(&mut tx).await?;
            isolated(&mut tx).await?;
            tx.commit().await?;
        }
        _ => return Err(StartError::HistoryHold),
    }
    db.unlock().await?;
    Ok(())
}

fn bounded_file(path: &std::path::Path) -> Result<zeroize::Zeroizing<String>, StartError> {
    let hold = |_| StartError::HistoryHold;
    let meta = path.symlink_metadata().map_err(hold)?;
    require(meta.is_file() && meta.len() <= 4096)?;
    let mut text = zeroize::Zeroizing::new(String::new());
    std::fs::File::open(path)
        .map_err(hold)?
        .take(4097)
        .read_to_string(&mut text)
        .map_err(hold)?;
    require(text.len() <= 4096)?;
    Ok(text)
}

// Only the desktop supervisor calls this read-only probe. Compare its checked
// address before connecting, then match the live postmaster to the local cluster.
pub(super) async fn check(config: &Config, cluster: &str) -> Result<(), StartError> {
    use std::{fs, path::Path};
    use zeroize::Zeroizing;
    let path = Path::new(cluster);
    let pid = path.join("postmaster.pid");
    let hold = |_| StartError::HistoryHold;
    require(path.is_absolute() && !path.is_symlink() && !pid.is_symlink())?;
    let before = bounded_file(&pid)?;
    let lines: Vec<_> = before.lines().collect();
    require(
        lines.len() >= 8
            && lines[7].trim() == "ready"
            && fs::canonicalize(lines[1]).map_err(hold)? == path.canonicalize().map_err(hold)?,
    )?;
    let mut url = Zeroizing::new(String::new());
    io::stdin()
        .take(4097)
        .read_to_string(&mut url)
        .map_err(hold)?;
    require(
        !url.is_empty()
            && url.len() <= 4096
            && url.trim() == url.as_str()
            && url == bounded_file(&config.database_url_file)?,
    )?;
    let options = url.parse::<sqlx::postgres::PgConnectOptions>()?;
    #[cfg(unix)]
    require(
        options
            .get_socket()
            .is_some_and(|socket| socket == Path::new(lines[4])),
    )?;
    let mut db = PgConnection::connect_with(&options).await?;
    let mut tx = db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    require(
        sqlx::query_scalar(
            "SELECT current_database() = 'anima' AND current_user = 'anima_owner'
         AND floor(extract(epoch FROM pg_postmaster_start_time()))::bigint::text = $1
         AND current_setting('port') = $2",
        )
        .bind(lines[2])
        .bind(lines[3])
        .fetch_one(&mut *tx)
        .await?,
    )?;
    #[cfg(unix)]
    require(
        sqlx::query_scalar("SELECT inet_server_addr() IS NULL")
            .fetch_one(&mut *tx)
            .await?,
    )?;
    require(matches!(inspect(&mut tx).await?, State::Ready))?;
    tx.commit().await?;
    require(before == bounded_file(&pid)?)?;
    println!("history-1134-ready");
    Ok(())
}
