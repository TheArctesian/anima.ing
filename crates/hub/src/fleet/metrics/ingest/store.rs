//! The only SQL on `metrics.daemons` and `metrics.enrolments` (K2 0710, 0712, 0716, 0717, 0718,
//! 0722); lookups are by hash only.

use daemon_core::wire::{CodeHash, TokenHash};
use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};

use crate::ids::DeviceId;

/// Deletes the device's unused codes, so only the next one works (K8 Section 3).
pub(super) async fn void_unused_codes(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM metrics.enrolments WHERE device_id = $1 AND used_at IS NULL")
        .bind(device)
        .execute(conn)
        .await?;
    Ok(())
}

pub(super) async fn insert_code(
    conn: &mut PgConnection,
    code: CodeHash,
    device: DeviceId,
    expires_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO metrics.enrolments (code_sha256, device_id, expires_at) VALUES ($1, $2, $3)",
    )
    .bind(code.to_bytes().as_slice())
    .bind(device)
    .bind(expires_at)
    .execute(conn)
    .await?;
    Ok(())
}

/// Two uses at once cannot both pass: the second waits for the row lock, then finds it used (MET-012).
pub(super) async fn use_code(
    db: &PgPool,
    code: CodeHash,
    now: DateTime<Utc>,
) -> Result<Option<DeviceId>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE metrics.enrolments SET used_at = $2 \
         WHERE code_sha256 = $1 AND used_at IS NULL AND expires_at > $2 RETURNING device_id",
    )
    .bind(code.to_bytes().as_slice())
    .bind(now)
    .fetch_optional(db)
    .await
}

/// Staleness, version and need are cleared: the new daemon has sent no batch yet (MET-018, R-122,
/// R-364). Returns whether the replaced daemon waited for a person.
pub(super) async fn replace_token(
    conn: &mut PgConnection,
    device: DeviceId,
    token: TokenHash,
    expires_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let needed: Option<bool> = sqlx::query_scalar(
        "SELECT need IS NOT NULL FROM metrics.daemons WHERE device_id = $1 FOR UPDATE",
    )
    .bind(device)
    .fetch_optional(&mut *conn)
    .await?;
    sqlx::query(
        "INSERT INTO metrics.daemons (device_id, token_sha256, expires_at) VALUES ($1, $2, $3) \
         ON CONFLICT (device_id) DO UPDATE SET token_sha256 = excluded.token_sha256, before_keys = false, \
             expires_at = excluded.expires_at, next_token_sha256 = NULL, next_expires_at = NULL, \
             last_batch_at = NULL, stale_at = NULL, daemon_version = NULL, need = NULL, rotate_asked_at = NULL",
    )
    .bind(device)
    .bind(token.to_bytes().as_slice())
    .bind(expires_at)
    .execute(&mut *conn)
    .await?;
    crate::fleet::agent_threads::remote::clear_offers(conn, device).await?;
    Ok(needed.unwrap_or(false))
}

/// A renewed token is promoted on first use, ending the one it replaced (MET-013), and the key
/// its renewal brought becomes `confirmed` in the same transaction (K10 Section 15.7). The
/// promotion runs first, so a concurrent first use waits for the row and then finds the token
/// current.
pub(super) async fn holder(
    db: &PgPool,
    token: TokenHash,
    now: DateTime<Utc>,
) -> Result<Option<DeviceId>, sqlx::Error> {
    let hash = token.to_bytes();
    let mut tx = db.begin().await?;
    let promoted: Option<DeviceId> = sqlx::query_scalar(
        "UPDATE metrics.daemons SET token_sha256 = next_token_sha256, \
             expires_at = next_expires_at, next_token_sha256 = NULL, next_expires_at = NULL \
         WHERE next_token_sha256 = $1 AND next_expires_at > $2 RETURNING device_id",
    )
    .bind(hash.as_slice())
    .bind(now)
    .fetch_optional(&mut *tx)
    .await?;
    if let Some(device) = promoted {
        super::device_key::store::promote_next(&mut tx, device, now).await?;
        tx.commit().await?;
        return Ok(promoted);
    }
    // Nothing was written: the transaction rolls back when it drops.
    sqlx::query_scalar(
        "SELECT device_id FROM metrics.daemons WHERE token_sha256 = $1 AND expires_at > $2",
    )
    .bind(hash.as_slice())
    .bind(now)
    .fetch_optional(&mut *tx)
    .await
}

/// Replaces an unused renewed token (K8 Section 5); `None` when `current` was revoked or replaced.
pub(super) async fn set_next(
    conn: &mut PgConnection,
    current: TokenHash,
    next: TokenHash,
    (now, expires_at): (DateTime<Utc>, DateTime<Utc>),
) -> Result<Option<DeviceId>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE metrics.daemons SET next_token_sha256 = $2, next_expires_at = $4 \
         WHERE token_sha256 = $1 AND expires_at > $3 RETURNING device_id",
    )
    .bind(current.to_bytes().as_slice())
    .bind(next.to_bytes().as_slice())
    .bind(now)
    .bind(expires_at)
    .fetch_optional(conn)
    .await
}

/// Whether the code, used or not, is still stored for the device: a revoke deletes it.
pub(super) async fn code_kept(
    conn: &mut PgConnection,
    code: CodeHash,
    device: DeviceId,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM metrics.enrolments WHERE code_sha256 = $1 AND device_id = $2)",
    )
    .bind(code.to_bytes().as_slice())
    .bind(device)
    .fetch_one(conn)
    .await
}

/// Deletes used codes too, so an exchange whose code was redeemed before the revoke finds it gone.
pub(super) async fn revoke(conn: &mut PgConnection, device: DeviceId) -> Result<bool, sqlx::Error> {
    let deleted = sqlx::query("DELETE FROM metrics.daemons WHERE device_id = $1")
        .bind(device)
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM metrics.enrolments WHERE device_id = $1")
        .bind(device)
        .execute(&mut *conn)
        .await?;
    crate::fleet::agent_threads::remote::clear_offers(conn, device).await?;
    Ok(deleted.rows_affected() > 0)
}

/// Whether the batch's daemon was marked stale, and whether it waited for a person (R-364).
pub(super) struct Taken {
    pub(super) was_stale: bool,
    pub(super) needed: bool,
}

pub(super) async fn lock_token(
    conn: &mut PgConnection,
    device: DeviceId,
    token: TokenHash,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    Ok(lock_token_until(conn, device, token, now).await?.is_some())
}

/// Reads the exact current enrollment under the same lock as W7 confirmation and renewal.
pub(super) async fn follow_enrollment(
    conn: &mut PgConnection,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<Option<(Vec<u8>, DateTime<Utc>)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT token_sha256, expires_at FROM metrics.daemons
         WHERE device_id = $1 AND expires_at > $2 FOR UPDATE",
    )
    .bind(device)
    .bind(now)
    .fetch_optional(conn)
    .await
}

pub(super) async fn lock_token_until(
    conn: &mut PgConnection,
    device: DeviceId,
    token: TokenHash,
    now: DateTime<Utc>,
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT expires_at FROM metrics.daemons
         WHERE device_id = $1 AND token_sha256 = $2 AND expires_at > $3 FOR UPDATE",
    )
    .bind(device)
    .bind(token.to_bytes().as_slice())
    .bind(now)
    .fetch_optional(conn)
    .await
}

/// Clears the stale mark and the need (R-364); `None` when the token was revoked or replaced
/// since it was checked (MET-013, MET-018).
pub(super) async fn take_batch(
    conn: &mut PgConnection,
    device: DeviceId,
    token: TokenHash,
    now: DateTime<Utc>,
) -> Result<Option<Taken>, sqlx::Error> {
    let row: Option<(bool, bool)> = sqlx::query_as(
        "WITH old AS ( \
            SELECT device_id, stale_at, need FROM metrics.daemons \
            WHERE device_id = $1 AND token_sha256 = $2 AND expires_at > $3 FOR UPDATE) \
         UPDATE metrics.daemons a \
         SET last_batch_at = GREATEST(a.last_batch_at, $3), stale_at = NULL, need = NULL \
         FROM old \
         WHERE a.device_id = old.device_id \
         RETURNING old.stale_at IS NOT NULL, old.need IS NOT NULL",
    )
    .bind(device)
    .bind(token.to_bytes().as_slice())
    .bind(now)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|(was_stale, needed)| Taken { was_stale, needed }))
}

/// `None` is a daemon older than R-122; an earlier batch that commits later keeps the newer version.
pub(super) async fn record_version(
    conn: &mut PgConnection,
    device: DeviceId,
    version: Option<&str>,
    at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE metrics.daemons SET daemon_version = $2 \
         WHERE device_id = $1 AND last_batch_at = $3",
    )
    .bind(device)
    .bind(version)
    .bind(at)
    .execute(conn)
    .await?;
    Ok(())
}

/// The daemon version of each of `devices` whose last batch had one (R-122).
pub(in crate::fleet::metrics) async fn daemon_versions(
    db: &PgPool,
    devices: &[DeviceId],
) -> Result<HashMap<DeviceId, String>, sqlx::Error> {
    let rows: Vec<(DeviceId, String)> = sqlx::query_as(
        "SELECT device_id, daemon_version FROM metrics.daemons \
         WHERE device_id = ANY($1) AND daemon_version IS NOT NULL",
    )
    .bind(devices)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().collect())
}

/// A need is not set once a batch came after `batch_after`: that daemon holds its token (R-364).
/// `None` when the device has no daemon token, else whether the need changed.
pub(super) async fn set_need(
    conn: &mut PgConnection,
    device: DeviceId,
    need: Option<&str>,
    batch_after: DateTime<Utc>,
) -> Result<Option<bool>, sqlx::Error> {
    sqlx::query_scalar(
        "WITH old AS ( \
            SELECT device_id, need, last_batch_at FROM metrics.daemons \
            WHERE device_id = $1 FOR UPDATE) \
         UPDATE metrics.daemons a \
         SET need = CASE WHEN $2::text IS NOT NULL AND old.last_batch_at > $3 \
             THEN old.need ELSE $2::text END \
         FROM old \
         WHERE a.device_id = old.device_id RETURNING a.need IS DISTINCT FROM old.need",
    )
    .bind(device)
    .bind(need)
    .bind(batch_after)
    .fetch_optional(conn)
    .await
}

/// The need of the daemon of each of `devices` that has one (R-364).
pub(in crate::fleet::metrics) async fn daemon_needs(
    db: &PgPool,
    devices: &[DeviceId],
) -> Result<HashMap<DeviceId, String>, sqlx::Error> {
    let rows: Vec<(DeviceId, String)> = sqlx::query_as(
        "SELECT device_id, need FROM metrics.daemons \
         WHERE device_id = ANY($1) AND need IS NOT NULL",
    )
    .bind(devices)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().collect())
}

/// The devices whose daemon has sent a batch, none since before `cutoff`, and is not marked
/// stale yet (MET-018).
pub(super) async fn overdue(
    db: &PgPool,
    cutoff: DateTime<Utc>,
) -> Result<Vec<DeviceId>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT device_id FROM metrics.daemons \
         WHERE stale_at IS NULL AND last_batch_at < $1 ORDER BY device_id",
    )
    .bind(cutoff)
    .fetch_all(db)
    .await
}

pub(super) async fn mark_stale(
    conn: &mut PgConnection,
    device: DeviceId,
    (cutoff, now): (DateTime<Utc>, DateTime<Utc>),
) -> Result<bool, sqlx::Error> {
    let marked = sqlx::query(
        "UPDATE metrics.daemons SET stale_at = $3 \
         WHERE device_id = $1 AND stale_at IS NULL AND last_batch_at < $2",
    )
    .bind(device)
    .bind(cutoff)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(marked.rows_affected() > 0)
}

/// Of `devices`, those with no fresh daemon: no token, no batch yet, or marked stale (MET-018).
pub(super) async fn without_fresh_daemon(
    db: &PgPool,
    devices: &[DeviceId],
) -> Result<Vec<DeviceId>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT d FROM unnest($1::uuid[]) AS d WHERE NOT EXISTS ( \
            SELECT 1 FROM metrics.daemons a WHERE a.device_id = d \
            AND a.last_batch_at IS NOT NULL AND a.stale_at IS NULL)",
    )
    .bind(devices)
    .fetch_all(db)
    .await
}
