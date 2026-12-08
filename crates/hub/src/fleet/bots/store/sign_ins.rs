//! The only SQL of `bots.hub_sign_ins`: the copies of the sign-ins that the hub keeps (THR-264).
//! A read for a list gives the program, the node and the time only; the sealed value is read by
//! [`sealed`] alone, for the runner.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor};

use super::super::{Error, model::Program, sign_ins::CopiedSignIn};
use crate::{fleet::credentials::Sealed, ids::DeviceId};

fn copied(
    (program, device, copied_at): (String, DeviceId, DateTime<Utc>),
) -> Result<CopiedSignIn, Error> {
    Ok(CopiedSignIn {
        program: Program::parse(&program).ok_or(Error::Unreadable)?,
        device,
        copied_at,
    })
}

/// Each copy, by program; no sealed value.
pub(in crate::fleet::bots) async fn list(
    conn: impl PgExecutor<'_>,
) -> Result<Vec<CopiedSignIn>, Error> {
    let rows: Vec<(String, DeviceId, DateTime<Utc>)> = sqlx::query_as(
        "SELECT program, device_id, copied_at FROM bots.hub_sign_ins ORDER BY program",
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter().map(copied).collect()
}

/// Keeps the sealed copy of `program`; it replaces an earlier copy of that program.
pub(in crate::fleet::bots) async fn keep(
    conn: &mut PgConnection,
    (program, device): (Program, DeviceId),
    sealed: &Sealed,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO bots.hub_sign_ins (program, device_id, copied_at, key_id, nonce, ciphertext) \
         VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (program) DO UPDATE SET \
         device_id = $2, copied_at = $3, key_id = $4, nonce = $5, ciphertext = $6",
    )
    .bind(program.as_str())
    .bind(device)
    .bind(now)
    .bind(sealed.key_id())
    .bind(sealed.nonce())
    .bind(sealed.ciphertext())
    .execute(conn)
    .await?;
    Ok(())
}

/// Deletes the copy of `program`; with `device`, only a copy that came from that node. Returns
/// the deleted copy.
pub(in crate::fleet::bots) async fn remove(
    conn: &mut PgConnection,
    program: Program,
    device: Option<DeviceId>,
) -> Result<Option<CopiedSignIn>, Error> {
    let row: Option<(String, DeviceId, DateTime<Utc>)> = sqlx::query_as(
        "DELETE FROM bots.hub_sign_ins WHERE program = $1 \
         AND ($2::uuid IS NULL OR device_id = $2) RETURNING program, device_id, copied_at",
    )
    .bind(program.as_str())
    .bind(device)
    .fetch_optional(conn)
    .await?;
    row.map(copied).transpose()
}

/// Deletes each copy that came from `device`. Returns the deleted copies.
pub(in crate::fleet::bots) async fn remove_from_device(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<Vec<CopiedSignIn>, Error> {
    let rows: Vec<(String, DeviceId, DateTime<Utc>)> = sqlx::query_as(
        "DELETE FROM bots.hub_sign_ins WHERE device_id = $1 \
         RETURNING program, device_id, copied_at",
    )
    .bind(device)
    .fetch_all(conn)
    .await?;
    rows.into_iter().map(copied).collect()
}

/// The node of the copy of `program` and its sealed value; `None` when the hub holds none.
pub(in crate::fleet::bots) async fn sealed(
    conn: impl PgExecutor<'_>,
    program: Program,
) -> Result<Option<(DeviceId, Sealed)>, Error> {
    let row: Option<(DeviceId, String, Vec<u8>, Vec<u8>)> = sqlx::query_as(
        "SELECT device_id, key_id, nonce, ciphertext FROM bots.hub_sign_ins WHERE program = $1",
    )
    .bind(program.as_str())
    .fetch_optional(conn)
    .await?;
    row.map(|(device, key_id, nonce, ciphertext)| {
        Sealed::from_parts(&nonce, ciphertext, key_id)
            .map(|sealed| (device, sealed))
            .map_err(|_| Error::Unreadable)
    })
    .transpose()
}
