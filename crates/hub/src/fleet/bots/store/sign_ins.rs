//! The only SQL of `bots.hub_sign_ins`: the copies of the sign-ins that the hub keeps (THR-264).
//! A read for a list gives the program, the node, the time and the revision only; the sealed value
//! is read by [`sealed`] alone, for the runner.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor};

use super::super::{Error, model::Program, sign_ins::CopiedSignIn};
use crate::{fleet::credentials::Sealed, ids::DeviceId};

/// The columns of a copy that a read may give: never the sealed value.
const COPY: &str = "program, device_id, copied_at, copy";

type Row = (String, Option<DeviceId>, DateTime<Utc>, i64);
/// The node (none for a sign-in that the hub made itself), the revision, and the key ID, nonce and ciphertext of a sealed copy.
type SealedRow = (Option<DeviceId>, i64, String, Vec<u8>, Vec<u8>);

/// The node of a copy and its revision.
type Place = (Option<DeviceId>, u64);

fn copied((program, device, copied_at, copy): Row) -> Result<CopiedSignIn, Error> {
    Ok(CopiedSignIn {
        program: Program::parse(&program).ok_or(Error::Unreadable)?,
        device,
        copied_at,
        copy: revision(copy)?,
    })
}

fn revision(copy: i64) -> Result<u64, Error> {
    u64::try_from(copy).map_err(|_| Error::Unreadable)
}

/// A revision as the column holds it; one above the column's range matches no row.
fn stored(copy: u64) -> i64 {
    i64::try_from(copy).unwrap_or(i64::MAX)
}

/// Each copy, by program; no sealed value.
pub(in crate::fleet::bots) async fn list(
    conn: impl PgExecutor<'_>,
) -> Result<Vec<CopiedSignIn>, Error> {
    let rows: Vec<Row> = sqlx::query_as(&format!(
        "SELECT {COPY} FROM bots.hub_sign_ins ORDER BY program"
    ))
    .fetch_all(conn)
    .await?;
    rows.into_iter().map(copied).collect()
}

/// Keeps the sealed copy of `program`; it replaces an earlier copy of that program and takes the
/// next revision of the sequence, which never repeats (K12 Section 8.1). Returns the revision.
pub(in crate::fleet::bots) async fn keep(
    conn: &mut PgConnection,
    (program, device): (Program, Option<DeviceId>),
    sealed: &Sealed,
    now: DateTime<Utc>,
) -> Result<u64, Error> {
    let copy: i64 = sqlx::query_scalar(
        "INSERT INTO bots.hub_sign_ins (program, device_id, copied_at, key_id, nonce, ciphertext) \
         VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (program) DO UPDATE SET \
         device_id = $2, copied_at = $3, key_id = $4, nonce = $5, ciphertext = $6, \
         copy = nextval('bots.hub_sign_in_copies') RETURNING copy",
    )
    .bind(program.as_str())
    .bind(device)
    .bind(now)
    .bind(sealed.key_id())
    .bind(sealed.nonce())
    .bind(sealed.ciphertext())
    .fetch_one(conn)
    .await?;
    revision(copy)
}

/// The node and the revision of the copy of `program`, locked until the end of the transaction,
/// so two refreshes of one revision cannot both pass (K12 Section 8.2). `None` when the hub holds
/// none.
pub(in crate::fleet::bots) async fn current(
    conn: &mut PgConnection,
    program: Program,
) -> Result<Option<Place>, Error> {
    let row: Option<(Option<DeviceId>, i64)> = sqlx::query_as(
        "SELECT device_id, copy FROM bots.hub_sign_ins WHERE program = $1 FOR UPDATE",
    )
    .bind(program.as_str())
    .fetch_optional(conn)
    .await?;
    row.map(|(device, copy)| Ok((device, revision(copy)?)))
        .transpose()
}

/// Replaces the sealed value of the copy of `program` at revision `copy` and gives it the next
/// revision of the sequence. Returns the new revision; `None` when the row is no longer at `copy`.
pub(in crate::fleet::bots) async fn refresh(
    conn: &mut PgConnection,
    (program, copy): (Program, u64),
    sealed: &Sealed,
) -> Result<Option<u64>, Error> {
    let next: Option<i64> = sqlx::query_scalar(
        "UPDATE bots.hub_sign_ins SET key_id = $3, nonce = $4, ciphertext = $5, \
         copy = nextval('bots.hub_sign_in_copies') \
         WHERE program = $1 AND copy = $2 RETURNING copy",
    )
    .bind(program.as_str())
    .bind(stored(copy))
    .bind(sealed.key_id())
    .bind(sealed.nonce())
    .bind(sealed.ciphertext())
    .fetch_optional(conn)
    .await?;
    next.map(revision).transpose()
}

/// Deletes the copy of `program`; with `device`, only a copy that came from that node. Returns
/// the deleted copy.
pub(in crate::fleet::bots) async fn remove(
    conn: &mut PgConnection,
    program: Program,
    device: Option<DeviceId>,
) -> Result<Option<CopiedSignIn>, Error> {
    let row: Option<Row> = sqlx::query_as(&format!(
        "DELETE FROM bots.hub_sign_ins WHERE program = $1 \
         AND ($2::uuid IS NULL OR device_id = $2) RETURNING {COPY}"
    ))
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
    let rows: Vec<Row> = sqlx::query_as(&format!(
        "DELETE FROM bots.hub_sign_ins WHERE device_id = $1 RETURNING {COPY}"
    ))
    .bind(device)
    .fetch_all(conn)
    .await?;
    rows.into_iter().map(copied).collect()
}

/// The node and the revision of the copy of `program`, and its sealed value; `None` when the hub
/// holds none.
pub(in crate::fleet::bots) async fn sealed(
    conn: impl PgExecutor<'_>,
    program: Program,
) -> Result<Option<(Option<DeviceId>, u64, Sealed)>, Error> {
    let row: Option<SealedRow> = sqlx::query_as(
        "SELECT device_id, copy, key_id, nonce, ciphertext FROM bots.hub_sign_ins \
         WHERE program = $1",
    )
    .bind(program.as_str())
    .fetch_optional(conn)
    .await?;
    row.map(|(device, copy, key_id, nonce, ciphertext)| {
        let sealed =
            Sealed::from_parts(&nonce, ciphertext, key_id).map_err(|_| Error::Unreadable)?;
        Ok((device, revision(copy)?, sealed))
    })
    .transpose()
}
