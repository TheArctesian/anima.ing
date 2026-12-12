//! The only SQL on `metrics.hub_identity`, `metrics.device_keys` and `metrics.signature_nonces`
//! (K2 0724; R-750).

use std::net::IpAddr;

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::device_key::{KeyId, PublicKey};
use daemon_core::wire::KeyOffer;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::ids::DeviceId;

mod person;

pub(in crate::fleet::metrics) use person::{KeyRow, ask_rotation, confirm, keys_of};

/// How long a device enrolled before task W7 may give its first key with no person (K10
/// Section 15.4, R-750 c).
pub(super) const FIRST_KEY_DAYS: TimeDelta = TimeDelta::days(7);

/// How often the time of the last signed request is written.
const TOUCH: TimeDelta = TimeDelta::minutes(1);

/// The identity of the hub and the time it first started with task W7.
pub(in crate::fleet::metrics) async fn identity<'e>(
    db: impl sqlx::PgExecutor<'e>,
) -> Result<(Uuid, DateTime<Utc>), sqlx::Error> {
    sqlx::query_as("SELECT hub_id, keys_since FROM metrics.hub_identity")
        .fetch_one(db)
        .await
}

/// The `confirmed` key of `device`.
pub(in crate::fleet::metrics) async fn confirmed<'e>(
    db: impl sqlx::PgExecutor<'e>,
    device: DeviceId,
) -> Result<Option<PublicKey>, sqlx::Error> {
    let der: Option<Vec<u8>> = sqlx::query_scalar(
        "SELECT public_der FROM metrics.device_keys WHERE device_id = $1 AND state = 'confirmed'",
    )
    .bind(device)
    .fetch_optional(db)
    .await?;
    // A row that does not read is refused, not taken as no key (fail closed).
    der.map(|der| {
        PublicKey::from_der(&der)
            .ok_or_else(|| sqlx::Error::Decode("a confirmed device key does not read".into()))
    })
    .transpose()
}

/// Whether `key` is still the `confirmed` key of `device`, in the caller's transaction, which
/// holds the row of the daemon: a person's confirmation or removal since the check of the
/// signature wins.
pub(in crate::fleet::metrics) async fn still_confirmed(
    conn: &mut PgConnection,
    device: DeviceId,
    key: &KeyId,
) -> Result<bool, sqlx::Error> {
    Ok(state_of(conn, device, key).await?.as_deref() == Some("confirmed"))
}

/// Keeps the pair of `device` and `nonce` until `expires_at`; false when it is kept already (a
/// replay). The pairs of the device that have expired go first.
pub(super) async fn take_nonce(
    db: &PgPool,
    device: DeviceId,
    nonce: &str,
    (now, expires_at): (DateTime<Utc>, DateTime<Utc>),
) -> Result<bool, sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query("DELETE FROM metrics.signature_nonces WHERE device_id = $1 AND expires_at <= $2")
        .bind(device)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    let taken = sqlx::query(
        "INSERT INTO metrics.signature_nonces (device_id, nonce, expires_at) VALUES ($1, $2, $3) \
         ON CONFLICT (device_id, nonce) DO NOTHING",
    )
    .bind(device)
    .bind(nonce)
    .bind(expires_at)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(taken.rows_affected() == 1)
}

/// The time of the last signed request, written at most once a minute.
pub(super) async fn touch(
    db: &PgPool,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE metrics.device_keys SET last_signed_at = $2 \
         WHERE device_id = $1 AND state = 'confirmed' \
           AND (last_signed_at IS NULL OR last_signed_at < $3)",
    )
    .bind(device)
    .bind(now)
    .bind(now - TOUCH)
    .execute(db)
    .await?;
    Ok(())
}

/// The state a key of the device has, if the device ever gave it.
async fn state_of(
    conn: &mut PgConnection,
    device: DeviceId,
    key: &KeyId,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT state FROM metrics.device_keys WHERE device_id = $1 AND key_id = $2")
        .bind(device)
        .bind(key.as_str())
        .fetch_optional(conn)
        .await
}

async fn insert(
    conn: &mut PgConnection,
    (device, key): (DeviceId, &KeyOffer),
    (state, first_use): (&str, bool),
    (address, now): (Option<IpAddr>, DateTime<Utc>),
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO metrics.device_keys \
            (device_id, key_id, public_der, kind, state, first_use, added_at, address, confirmed_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, CASE WHEN $5 = 'confirmed' THEN $7 END)",
    )
    .bind(device)
    .bind(key.public.id().as_str())
    .bind(key.public.der())
    .bind(key.kind.as_str())
    .bind(state)
    .bind(first_use)
    .bind(now)
    .bind(address)
    .execute(conn)
    .await?;
    Ok(())
}

/// Each key of the device that is not `retired` becomes `retired`, in the caller's transaction.
pub(in crate::fleet::metrics) async fn retire_all(
    conn: &mut PgConnection,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<u64, sqlx::Error> {
    // The row of the daemon orders this with a renewal and a confirmation (as `confirm`).
    sqlx::query("SELECT 1 FROM metrics.daemons WHERE device_id = $1 FOR UPDATE")
        .bind(device)
        .execute(&mut *conn)
        .await?;
    let retired = sqlx::query(
        "UPDATE metrics.device_keys SET state = 'retired', retired_at = $2 \
         WHERE device_id = $1 AND state <> 'retired'",
    )
    .bind(device)
    .bind(now)
    .execute(&mut *conn)
    .await?;
    if retired.rows_affected() > 0 {
        advance_threshold_enrollment(conn, device).await?;
    }
    Ok(retired.rows_affected())
}

async fn advance_threshold_enrollment(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE metrics.daemons SET threshold_enrollment_generation = gen_random_uuid()
         WHERE device_id = $1",
    )
    .bind(device)
    .execute(conn)
    .await?;
    Ok(())
}

/// The key of an enrolment, in the transaction that uses the code (K10 Section 15.4): each
/// key before it is `retired`, and `key`, when the daemon gave one, is `confirmed` at once,
/// as the operator made the code. A key the device gave before is `confirmed` again.
pub(in crate::fleet::metrics) async fn enrol(
    conn: &mut PgConnection,
    device: DeviceId,
    key: Option<&KeyOffer>,
    (address, now): (Option<IpAddr>, DateTime<Utc>),
) -> Result<(), sqlx::Error> {
    retire_all(conn, device, now).await?;
    let Some(key) = key else {
        return Ok(());
    };
    let again = sqlx::query(
        "UPDATE metrics.device_keys \
         SET state = 'confirmed', confirmed_at = $3, retired_at = NULL, first_use = false \
         WHERE device_id = $1 AND key_id = $2",
    )
    .bind(device)
    .bind(key.public.id().as_str())
    .bind(now)
    .execute(&mut *conn)
    .await?;
    if again.rows_affected() == 0 {
        insert(conn, (device, key), ("confirmed", false), (address, now)).await?;
    }
    Ok(())
}

/// What became of a key given to `POST /daemon/v1/device-key`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Added {
    /// Waits for the operator; `replaced` when it took the place of an earlier waiting key.
    Waiting { replaced: bool },
    /// The first key of a device enrolled before task W7, in the first 7 days.
    FirstUse,
    /// The key is the device's `confirmed` key already.
    Confirmed,
    /// The key is the waiting key already: nothing changed.
    StillWaiting,
    /// The device gave this key before and it was `retired` or is the next key.
    Refused,
}

/// Adds a key the device sent with its token (K10 Section 15.4), in the caller's transaction,
/// which locks the row of the daemon first.
pub(super) async fn add(
    conn: &mut PgConnection,
    device: DeviceId,
    key: &KeyOffer,
    (address, now): (Option<IpAddr>, DateTime<Utc>),
) -> Result<Added, sqlx::Error> {
    let before_keys: Option<bool> = sqlx::query_scalar(
        "SELECT before_keys FROM metrics.daemons WHERE device_id = $1 FOR UPDATE",
    )
    .bind(device)
    .fetch_optional(&mut *conn)
    .await?;
    match state_of(conn, device, &key.public.id()).await?.as_deref() {
        Some("confirmed") => return Ok(Added::Confirmed),
        Some("waiting") => return Ok(Added::StillWaiting),
        Some(_) => return Ok(Added::Refused),
        None => {}
    }
    let ever: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM metrics.device_keys WHERE device_id = $1)",
    )
    .bind(device)
    .fetch_one(&mut *conn)
    .await?;
    let since: DateTime<Utc> = sqlx::query_scalar("SELECT keys_since FROM metrics.hub_identity")
        .fetch_one(&mut *conn)
        .await?;
    if before_keys == Some(true) && !ever && now < since + FIRST_KEY_DAYS {
        insert(conn, (device, key), ("confirmed", true), (address, now)).await?;
        return Ok(Added::FirstUse);
    }
    let replaced =
        sqlx::query("DELETE FROM metrics.device_keys WHERE device_id = $1 AND state = 'waiting'")
            .bind(device)
            .execute(&mut *conn)
            .await?
            .rows_affected()
            > 0;
    insert(conn, (device, key), ("waiting", false), (address, now)).await?;
    Ok(Added::Waiting { replaced })
}

/// Keeps the key a renewal brought beside the next token, in the caller's transaction; the
/// rotation the operator asked for is done. False for a key the device gave before, other than
/// the next key itself (a renewal sent again).
pub(in crate::fleet::metrics) async fn set_next(
    conn: &mut PgConnection,
    device: DeviceId,
    key: &KeyOffer,
    (address, now): (Option<IpAddr>, DateTime<Utc>),
) -> Result<bool, sqlx::Error> {
    match state_of(conn, device, &key.public.id()).await?.as_deref() {
        Some("next") => return Ok(true),
        Some(_) => return Ok(false),
        None => {}
    }
    sqlx::query("DELETE FROM metrics.device_keys WHERE device_id = $1 AND state = 'next'")
        .bind(device)
        .execute(&mut *conn)
        .await?;
    insert(conn, (device, key), ("next", false), (address, now)).await?;
    sqlx::query("UPDATE metrics.daemons SET rotate_asked_at = NULL WHERE device_id = $1")
        .bind(device)
        .execute(conn)
        .await?;
    Ok(true)
}

/// At the first use of the next token: the next key becomes `confirmed` and the key before it
/// `retired`, in the transaction that stops the old token. Nothing happens when the renewal
/// brought no key.
pub(in crate::fleet::metrics) async fn promote_next(
    conn: &mut PgConnection,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    let has_next: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM metrics.device_keys WHERE device_id = $1 AND state = 'next')",
    )
    .bind(device)
    .fetch_one(&mut *conn)
    .await?;
    if !has_next {
        return Ok(());
    }
    sqlx::query(
        "UPDATE metrics.device_keys SET state = 'retired', retired_at = $2 \
         WHERE device_id = $1 AND state = 'confirmed'",
    )
    .bind(device)
    .bind(now)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE metrics.device_keys SET state = 'confirmed', confirmed_at = $2 \
         WHERE device_id = $1 AND state = 'next'",
    )
    .bind(device)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// Whether the operator asked for a rotation that no renewal has done yet.
pub(in crate::fleet::metrics) async fn rotation_asked(
    db: &PgPool,
    device: DeviceId,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query_scalar::<_, Option<DateTime<Utc>>>(
        "SELECT rotate_asked_at FROM metrics.daemons WHERE device_id = $1",
    )
    .bind(device)
    .fetch_optional(db)
    .await?
    .flatten()
    .is_some())
}
