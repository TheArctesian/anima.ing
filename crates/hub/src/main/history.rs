//! ROL-036. Only a fresh database or a compatible installation can migrate unattended.
use super::{Config, StartError, connect};
use anima_hub::{
    MIGRATIONS,
    fleet::rollout::{self, ledger::Applied, release::hub_release},
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use futures_util::TryStreamExt;
use sha2::{Digest, Sha256};
use sqlx::{Connection, PgConnection, migrate::Migrate};
use std::{
    io::{self, BufRead, IsTerminal, Read},
    time::{Duration, Instant},
};

const BACK: i64 = 1134;

// Fixed membership at the H128 transition. New migrations may arrive out of order.
// The embedded SQLx migrator remains the source of every expected checksum.
const BASELINE: &[i64] = &[
    1, 2, 3, 6, 10, 11, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 41, 42, 43, 44, 100, 110, 120, 121,
    130, 131, 132, 133, 134, 135, 200, 210, 220, 221, 222, 300, 302, 310, 320, 321, 322, 323, 324,
    325, 326, 400, 401, 500, 501, 502, 504, 505, 506, 507, 600, 601, 610, 611, 660, 661, 662, 700,
    701, 702, 710, 711, 712, 713, 714, 715, 716, 717, 718, 719, 720, 721, 722, 723, 724, 725, 726,
    727, 728, 800, 850, 851, 852, 853, 854, 855, 856, 900, 901, 920, 921, 960, 961, 962, 963, 964,
    965, 966, 980, 981, 982, 983, 984, 985, 989, 990, 991, 992, 993, 995, 996, 998, 999, 1000,
    1001, 1020, 1021, 1022, 1023, 1024, 1040, 1041, 1042, 1043, 1044, 1045, 1046, 1052, 1053, 1054,
    1060, 1061, 1062, 1063, 1064, 1080, 1081, 1082, 1083, 1084, 1085, 1086, 1087, 1100, 1101, 1102,
    1103, 1104, 1105, 1106, 1120, 1121, 1122, 1124, 1125, 1126, 1127, 1128, 1130, 1131, 1132, 1133,
    1134, 2000, 2020, 2030, 2040, 2050, 2060, 2061, 2070, 2080, 2090, 2200, 2201, 2202, 2203, 2204,
    2205, 2206, 2207, 2208, 2209, 2210, 2211, 2212, 2213, 2214, 2215, 2216, 2217, 2218, 2219, 2220,
    2221, 2222, 2223, 2224, 2225, 2226,
];

pub(super) fn require(ok: bool) -> Result<(), StartError> {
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

pub(super) enum State {
    Fresh,
    /// Each row is of this release, or of a newer release and may stay: their versions (ROL-070).
    Ready(Vec<i64>),
    Pending(String),
}

pub(super) async fn inspect(db: &mut PgConnection) -> Result<State, StartError> {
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
    if current {
        require(
            BASELINE
                .iter()
                .all(|v| rows.binary_search_by_key(v, |row| row.0).is_ok()),
        )?;
    }
    let mut newer = Vec::new();
    for (version, success, checksum) in rows {
        hash.update(version.to_be_bytes());
        hash.update(&checksum);
        match MIGRATIONS.iter().find(|m| m.version == version) {
            Some(own) => require(success && *own.checksum == checksum)?,
            None => newer.push(Applied {
                version,
                success,
                checksum,
            }),
        }
    }
    if current {
        let staying = newer_rows(db, &newer).await?;
        require_schema(db).await?;
        return Ok(State::Ready(staying));
    }
    require(newer.is_empty())?;
    Ok(State::Pending(URL_SAFE_NO_PAD.encode(hash.finalize())))
}

/// ROL-070: the rows of newer releases may stay only as the table that those releases keep
/// names them.
async fn newer_rows(db: &mut PgConnection, newer: &[Applied]) -> Result<Vec<i64>, StartError> {
    if newer.is_empty() {
        return Ok(Vec::new());
    }
    let versions: Vec<i64> = newer.iter().map(|row| row.version).collect();
    let named = rollout::store::compatible_of(db, &versions).await?;
    Ok(rollout::ledger::staying(newer, named.as_deref())?)
}

/// The release that names the compatible migrations of this program; none for a build with no
/// release version (ROL-070).
fn release() -> Option<String> {
    hub_release().map(|version| version.to_string())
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
    Ok((URL_SAFE_NO_PAD.encode(hash.finalize()), count))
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
        (State::Ready(newer), false) => apply_ready(&mut db, &newer).await?,
        (State::Fresh, false) => apply_fresh(&mut db).await?,
        (State::Pending(ledger), true) => reviewed(&mut db, &ledger).await?,
        _ => return Err(StartError::HistoryHold),
    }
    db.unlock().await?;
    Ok(())
}

async fn apply_ready(db: &mut PgConnection, newer: &[i64]) -> Result<(), StartError> {
    rollout::store::migrate(db, &MIGRATIONS, newer, release().as_deref()).await?;
    // The migrator ignored the rows of newer releases that `inspect` kept, and only those.
    require(matches!(inspect(db).await?, State::Ready(now) if now == newer))
}

// An interrupted fresh install must never leave a partial H128 ledger.
async fn apply_fresh(db: &mut PgConnection) -> Result<(), StartError> {
    let mut tx = db.begin().await?;
    rollout::store::migrate(&mut tx, &MIGRATIONS, &[], release().as_deref()).await?;
    require(matches!(inspect(&mut tx).await?, State::Ready(newer) if newer.is_empty()))?;
    tx.commit().await?;
    Ok(())
}

async fn reviewed(db: &mut PgConnection, ledger: &str) -> Result<(), StartError> {
    isolated(db).await?;
    let target: String = sqlx::query_scalar(
        "SELECT concat(datname, ' oid ', oid, ' session ', pg_backend_pid())
                 FROM pg_database WHERE datname = current_database()",
    )
    .fetch_one(&mut *db)
    .await?;
    let receipts = evidence(db).await?;
    sqlx::query("SET idle_session_timeout = '125s'")
        .execute(&mut *db)
        .await?;
    let started = confirm(&target, ledger, &receipts)?;
    apply_reviewed(db, ledger, receipts, started).await
}

async fn apply_reviewed(
    db: &mut PgConnection,
    ledger: &str,
    receipts: (String, u64),
    started: Instant,
) -> Result<(), StartError> {
    let mut tx = db.begin().await?;
    sqlx::query("LOCK TABLE public._sqlx_migrations, jobs.jobs IN ACCESS EXCLUSIVE MODE NOWAIT")
        .execute(&mut *tx)
        .await?;
    isolated(&mut tx).await?;
    require(matches!(inspect(&mut tx).await?, State::Pending(now) if now == ledger))?;
    require(evidence(&mut tx).await? == receipts && started.elapsed() < Duration::from_secs(120))?;
    rollout::store::migrate(&mut tx, &MIGRATIONS, &[], release().as_deref()).await?;
    require_schema(&mut tx).await?;
    isolated(&mut tx).await?;
    tx.commit().await?;
    Ok(())
}
