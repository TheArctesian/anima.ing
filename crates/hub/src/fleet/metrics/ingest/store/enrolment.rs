//! Atomic daemon enrollment changes and the provenance those changes retire.

use chrono::{DateTime, Utc};
use daemon_core::wire::TokenHash;
use std::collections::HashSet;

use sqlx::{PgConnection, PgPool};

use crate::ids::DeviceId;

/// Staleness, version, need and the report of Anima OS are cleared: the new daemon has sent no
/// batch yet (MET-018, R-122, R-364, R-905). Returns whether the replaced daemon waited for a
/// person.
pub(in crate::fleet::metrics::ingest) async fn replace_token(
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
             last_batch_at = NULL, code_poll_at = NULL, code_files = false, stale_at = NULL, daemon_version = NULL, build_version_known = NULL, build_commit = NULL, \
             build_architecture = NULL, build_updater = NULL, need = NULL, rotate_asked_at = NULL, \
             threshold_enrollment_generation = gen_random_uuid()",
    )
    .bind(device)
    .bind(token.to_bytes().as_slice())
    .bind(expires_at)
    .execute(&mut *conn)
    .await?;
    sqlx::query("DELETE FROM devices.map_fixes WHERE device_id=$1")
        .bind(device)
        .execute(&mut *conn)
        .await?;
    crate::fleet::agent_threads::remote::clear_offers(conn, device).await?;
    crate::work::jobs::invalidate_application_configuration(conn, device).await?;
    crate::fleet::os_updates::forget_report(conn, device).await?;
    crate::fleet::machine_checks::forget(conn, device).await?;
    Ok(needed.unwrap_or(false))
}

/// Deletes used codes too, so an exchange whose code was redeemed before the revoke finds it gone.
pub(in crate::fleet::metrics::ingest) async fn revoke(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<bool, sqlx::Error> {
    let deleted = sqlx::query("DELETE FROM metrics.daemons WHERE device_id = $1")
        .bind(device)
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM metrics.enrolments WHERE device_id = $1")
        .bind(device)
        .execute(&mut *conn)
        .await?;
    crate::fleet::agent_threads::remote::clear_offers(conn, device).await?;
    crate::work::jobs::invalidate_application_configuration(conn, device).await?;
    crate::fleet::os_updates::forget_report(conn, device).await?;
    crate::fleet::machine_checks::forget(conn, device).await?;
    Ok(deleted.rows_affected() > 0)
}

/// Caller holds the device lock. Never replace a pending renewal or an unused code.
/// A revoked daemon has no row and cannot qualify for recovery.
pub(in crate::fleet::metrics) async fn recoverable(
    conn: &mut PgConnection,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let eligible = sqlx::query_scalar::<_, bool>(
        "SELECT expires_at <= $2 AND (next_expires_at IS NULL OR next_expires_at <= $2)
         AND NOT EXISTS (SELECT 1 FROM metrics.enrolments
           WHERE device_id=$1 AND used_at IS NULL AND expires_at > $2)
         FROM metrics.daemons WHERE device_id=$1 FOR UPDATE",
    )
    .bind(device)
    .bind(now)
    .fetch_optional(conn)
    .await?;
    Ok(eligible == Some(true))
}

/// The devices of `devices` whose daemon token and its renewal both ended at `now`: their daemon
/// must enrol again (MET-013, ROL-043).
pub(in crate::fleet::metrics) async fn ended_tokens(
    db: &PgPool,
    devices: &[DeviceId],
    now: DateTime<Utc>,
) -> Result<HashSet<DeviceId>, sqlx::Error> {
    let rows: Vec<DeviceId> = sqlx::query_scalar(
        "SELECT device_id FROM metrics.daemons WHERE device_id = ANY($1) AND expires_at <= $2 \
             AND (next_expires_at IS NULL OR next_expires_at <= $2)",
    )
    .bind(devices)
    .bind(now)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().collect())
}
