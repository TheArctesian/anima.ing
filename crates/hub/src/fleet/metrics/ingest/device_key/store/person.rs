//! The SQL of what a person does with the key of a device (K10 Sections 15.7 and 15.10).

use std::net::IpAddr;

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};

use crate::ids::DeviceId;

/// A key of a device as a person sees it (K10 Section 15.10): no `retired` and no `next` key.
#[derive(Clone, Debug, sqlx::FromRow)]
pub(in crate::fleet::metrics) struct KeyRow {
    pub key_id: String,
    pub kind: String,
    pub state: String,
    pub first_use: bool,
    pub added_at: DateTime<Utc>,
    pub address: Option<IpAddr>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub last_signed_at: Option<DateTime<Utc>>,
}

/// The `confirmed` and the `waiting` key of `device`, the `confirmed` key first.
pub(in crate::fleet::metrics) async fn keys_of(
    db: &PgPool,
    device: DeviceId,
) -> Result<Vec<KeyRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT key_id, kind, state, first_use, added_at, address, confirmed_at, last_signed_at \
         FROM metrics.device_keys \
         WHERE device_id = $1 AND state IN ('confirmed', 'waiting') \
         ORDER BY state = 'waiting', added_at",
    )
    .bind(device)
    .fetch_all(db)
    .await
}

/// The person confirms the `waiting` key `key` (K10 Section 15.4), in the caller's transaction:
/// the key that was `confirmed` becomes `retired`, and a `next` key of a renewal goes, as it was
/// signed by that key. False, and nothing changes, when the `waiting` key is a different one.
pub(in crate::fleet::metrics) async fn confirm(
    conn: &mut PgConnection,
    device: DeviceId,
    key: &str,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    sqlx::query("SELECT 1 FROM metrics.daemons WHERE device_id = $1 FOR UPDATE")
        .bind(device)
        .execute(&mut *conn)
        .await?;
    let waiting: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM metrics.device_keys \
         WHERE device_id = $1 AND key_id = $2 AND state = 'waiting')",
    )
    .bind(device)
    .bind(key)
    .fetch_one(&mut *conn)
    .await?;
    if !waiting {
        return Ok(false);
    }
    sqlx::query(
        "UPDATE metrics.device_keys SET state = 'retired', retired_at = $2 \
         WHERE device_id = $1 AND state IN ('confirmed', 'next')",
    )
    .bind(device)
    .bind(now)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE metrics.device_keys SET state = 'confirmed', confirmed_at = $3 \
         WHERE device_id = $1 AND key_id = $2",
    )
    .bind(device)
    .bind(key)
    .bind(now)
    .execute(&mut *conn)
    .await?;
    // Explicit confirmation of another key is not a renewal signed by the current key.
    super::advance_threshold_enrollment(conn, device).await?;
    Ok(true)
}

/// The person asks for a rotation at once (K10 Section 15.7), in the caller's transaction; false
/// when the device has no daemon or no `confirmed` key to sign the renewal.
pub(in crate::fleet::metrics) async fn ask_rotation(
    conn: &mut PgConnection,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let asked = sqlx::query(
        "UPDATE metrics.daemons SET rotate_asked_at = $2 WHERE device_id = $1 \
           AND EXISTS (SELECT 1 FROM metrics.device_keys \
                       WHERE device_id = $1 AND state = 'confirmed')",
    )
    .bind(device)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(asked.rows_affected() == 1)
}
