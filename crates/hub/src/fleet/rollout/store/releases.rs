//! `rollout.releases`: the releases that the folder of kept releases held at its last full check
//! (ROL-008). The folder stays the source: a route checks the record again before it serves it.

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::super::{
    model::Release,
    release::{Wanted, target_text},
    said::target_named,
};

/// One release that the folder held at its last full check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    pub release: Release,
    /// An automatic rollout never takes it (ROL-036).
    pub restore_needed: bool,
    pub size: u64,
}

/// Keeps `held` as each release that the folder holds, in place of the releases before.
///
/// # Errors
///
/// The database failed.
pub async fn replace(db: &PgPool, held: &[Held], now: DateTime<Utc>) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query("DELETE FROM rollout.releases")
        .execute(&mut *tx)
        .await?;
    for one in held {
        sqlx::query(
            "INSERT INTO rollout.releases (target, version, replaces_from, restore_needed, size, \
                 checked_at) VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(target_text(one.release.target))
        .bind(one.release.version.to_string())
        .bind(one.release.replaces_from.to_string())
        .bind(one.restore_needed)
        .bind(i64::try_from(one.size).unwrap_or(i64::MAX))
        .bind(now)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await
}

/// Each release that the folder held at its last full check, highest version first.
///
/// # Errors
///
/// The database failed.
pub async fn held(db: &PgPool) -> Result<Vec<Held>, sqlx::Error> {
    let rows: Vec<(String, String, String, bool, i64)> = sqlx::query_as(
        "SELECT target, version, replaces_from, restore_needed, size FROM rollout.releases",
    )
    .fetch_all(db)
    .await?;
    let mut held: Vec<Held> = rows
        .into_iter()
        .filter_map(|(target, version, replaces_from, restore_needed, size)| {
            Some(Held {
                release: Release {
                    version: version.parse().ok()?,
                    target: target_named(&target)?,
                    replaces_from: replaces_from.parse().ok()?,
                },
                restore_needed,
                size: u64::try_from(size).ok()?,
            })
        })
        .collect();
    held.sort_by_key(|one| std::cmp::Reverse(one.release.version));
    Ok(held)
}

/// The version that each machine runs and the version that it keeps as its previous one, for the
/// target that it said: the releases that a rollback needs (ROL-017, ROL-027).
///
/// # Errors
///
/// The database failed.
pub async fn needed(db: &PgPool) -> Result<Vec<Wanted>, sqlx::Error> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT DISTINCT machines.target, version FROM rollout.machines \
         CROSS JOIN LATERAL unnest(ARRAY[machines.installed, machines.previous]) AS version \
         WHERE machines.said AND machines.target IS NOT NULL AND version IS NOT NULL",
    )
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(target, version)| {
            Some(Wanted {
                version: version.parse().ok()?,
                target: target_named(&target)?,
            })
        })
        .collect())
}
