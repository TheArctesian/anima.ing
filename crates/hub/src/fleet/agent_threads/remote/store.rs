use chrono::{DateTime, TimeDelta, Utc};
use serde::Serialize;
use sqlx::{PgConnection, PgExecutor, PgPool};
use uuid::Uuid;

use super::{Error, Launch, Owner};
use crate::{
    fleet::devices::{self, MetricsSource},
    ids::DeviceId,
};

pub(super) const TEN_MINUTES: TimeDelta = TimeDelta::minutes(10);
pub(super) const FRESH: TimeDelta = TimeDelta::seconds(30);

pub(super) async fn now(conn: &mut PgConnection) -> Result<DateTime<Utc>, sqlx::Error> {
    sqlx::query_scalar("SELECT clock_timestamp()")
        .fetch_one(conn)
        .await
}

pub(super) async fn lock_device(conn: &mut PgConnection, device: Uuid) -> Result<(), Error> {
    match devices::lock_metrics_source(conn, DeviceId::from(device)).await {
        Ok(MetricsSource::Daemon) => Ok(()),
        Ok(_) | Err(devices::Error::NotFound(_)) => Err(Error::Refused("DEVICE_NOT_FOUND")),
        Err(devices::Error::Database(error)) => Err(error.into()),
        Err(_) => Err(Error::Refused("UNAVAILABLE")),
    }
}

pub(super) async fn blocked(
    conn: &mut PgConnection,
    device: Uuid,
    at: DateTime<Utc>,
) -> Result<bool, Error> {
    crate::work::jobs::blocks_dispatch(conn, DeviceId::from(device), at)
        .await
        .map_err(Error::Jobs)
}

/// Whether the last claim of the device said that it takes work (USE-004), which a start with no
/// person present needs (OD-THR150 B). The caller holds the device lock.
pub(super) async fn takes_work(
    conn: &mut PgConnection,
    device: Uuid,
    at: DateTime<Utc>,
) -> Result<bool, Error> {
    crate::work::jobs::takes_work(conn, DeviceId::from(device), at)
        .await
        .map_err(Error::Jobs)
}

pub(super) async fn credential_is_live(
    conn: &mut PgConnection,
    device: Uuid,
    at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM metrics.daemons WHERE device_id = $1 AND expires_at > $2)",
    )
    .bind(device)
    .bind(at)
    .fetch_one(conn)
    .await
}

pub(super) async fn launch(
    conn: &mut PgConnection,
    account: Uuid,
    id: Uuid,
) -> Result<Launch, Error> {
    sqlx::query_as("SELECT * FROM agent_threads.launches WHERE account_id = $1 AND launch_id = $2")
        .bind(account)
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or(Error::Refused("LAUNCH_UNKNOWN"))
}

/// The device of a launch; `None` for a launch on the hub (R-780).
pub(super) async fn launch_device(
    conn: &mut PgConnection,
    account: Uuid,
    id: Uuid,
) -> Result<Option<Uuid>, Error> {
    sqlx::query_scalar(
        "SELECT device_id FROM agent_threads.launches WHERE account_id = $1 AND launch_id = $2",
    )
    .bind(account)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(Error::Refused("LAUNCH_UNKNOWN"))
}

/// Whether `device` is a device of this hub whose daemon holds a token that has not expired: a
/// node that a start can name (K8, K10 Section 6.5).
pub(super) async fn enrolled_daemon(db: &sqlx::PgPool, device: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM devices.devices device
           JOIN metrics.daemons enrolled ON enrolled.device_id = device.id
          WHERE device.id = $1 AND device.metrics_source = 'daemon'
            AND enrolled.expires_at > clock_timestamp())",
    )
    .bind(device)
    .fetch_one(db)
    .await
}

pub(in crate::fleet) async fn operator(conn: &mut PgConnection) -> Result<Uuid, Error> {
    sqlx::query_scalar("SELECT id FROM access.operators")
        .fetch_optional(conn)
        .await?
        .ok_or(Error::Refused("TOKEN_REFUSED"))
}

pub(super) async fn expire_waiting(
    conn: &mut PgConnection,
    device: Uuid,
    at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE agent_threads.remote_commands SET state = 'expired', payload = NULL, closed_at = $2
         WHERE device_id = $1 AND state = 'waiting' AND deadline <= $2",
    )
    .bind(device)
    .bind(at)
    .execute(conn)
    .await?;
    Ok(())
}

pub(super) async fn capacity(
    conn: &mut PgConnection,
    device: Uuid,
    prompt: bool,
) -> Result<(), Error> {
    let (total, prompts): (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE kind = 'prompt') FROM agent_threads.remote_commands
         WHERE device_id = $1 AND state IN ('waiting', 'delivered')",
    )
    .bind(device)
    .fetch_one(conn)
    .await?;
    if total >= 32 || (prompt && prompts >= 31) {
        return Err(Error::Refused("COMMANDS_FULL"));
    }
    Ok(())
}

pub(super) async fn fingerprint(
    conn: &mut PgConnection,
    version: i16,
    domain: &str,
    input: &impl Serialize,
) -> Result<Vec<u8>, Error> {
    let key: Vec<u8> =
        sqlx::query_scalar("SELECT key FROM agent_threads.fingerprint_keys WHERE version = $1")
            .bind(version)
            .fetch_one(conn)
            .await?;
    let key = zeroize::Zeroizing::new(key);
    let mut mac =
        ring::hmac::Context::with_key(&ring::hmac::Key::new(ring::hmac::HMAC_SHA256, &key));
    mac.update(domain.as_bytes());
    mac.update(&[0]);
    mac.update(&zeroize::Zeroizing::new(serde_json::to_vec(input)?));
    Ok(mac.sign().as_ref().to_vec())
}

pub(super) async fn reserve_record(
    conn: &mut PgConnection,
    key: i16,
    bytes: i32,
) -> Result<(), Error> {
    let updated = sqlx::query(
        "UPDATE agent_threads.fingerprint_keys
         SET records = records + 1, receipt_bytes = receipt_bytes + $2
         WHERE version = $1 AND records < 100000 AND receipt_bytes + $2 <= receipt_byte_cap",
    )
    .bind(key)
    .bind(i64::from(bytes))
    .execute(conn)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(Error::Refused("COMMANDS_FULL"));
    }
    Ok(())
}

pub(super) async fn close_first(
    conn: &mut PgConnection,
    (owner, launch, cause): (Owner, &Launch, &str),
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE agent_threads.remote_commands SET state = 'refused', cause = $3, payload = NULL, closed_at = clock_timestamp()
         WHERE account_id = $1 AND command_id = $2 AND state = 'waiting'",
    )
    .bind(owner.account)
    .bind(launch.first_command.to_string())
    .bind(cause)
    .execute(conn)
    .await?;
    Ok(())
}

pub(super) async fn lock_id(
    conn: &mut PgConnection,
    account: Uuid,
    id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 308031))")
        .bind(format!("{account}/{id}"))
        .execute(conn)
        .await?;
    Ok(())
}

/// A receipt outlives its device. Lock an extant device to serialize with delivery and
/// publication, but continue if it is gone or has changed its source.
pub(super) async fn lock_receipt_device(
    conn: &mut PgConnection,
    device: Uuid,
) -> Result<bool, Error> {
    match devices::lock_metrics_source(conn, DeviceId::from(device)).await {
        Ok(source) => Ok(source == MetricsSource::Daemon),
        Err(devices::Error::NotFound(_)) => Ok(false),
        Err(devices::Error::Database(error)) => Err(error.into()),
        Err(_) => Err(Error::Refused("UNAVAILABLE")),
    }
}

pub(super) async fn lock_existing(conn: &mut PgConnection, device: Uuid) -> Result<(), Error> {
    match devices::lock(conn, DeviceId::from(device)).await {
        Ok(()) => Ok(()),
        Err(devices::Error::NotFound(_)) => Err(Error::Refused("THREAD_NOT_FOUND")),
        Err(devices::Error::Database(error)) => Err(error.into()),
        Err(_) => Err(Error::Refused("UNAVAILABLE")),
    }
}

pub(in crate::fleet) async fn clear_offers(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM agent_threads.start_offers WHERE device_id = $1")
        .bind(device)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "UPDATE agent_threads.control_offers SET offer = NULL, expires_at = clock_timestamp()
         FROM agent_threads.launches launch
         WHERE launch.account_id = control_offers.account_id
           AND launch.launch_id = control_offers.launch_id AND launch.device_id = $1",
    )
    .bind(device)
    .execute(conn)
    .await?;
    Ok(())
}

/// Whether `device` takes work now (USE-004): a node that "any device" may pick (THR-291).
pub(in crate::fleet) async fn takes_work_now(db: &PgPool, device: Uuid) -> Result<bool, Error> {
    let mut conn = db.acquire().await?;
    let at = now(&mut conn).await?;
    takes_work(&mut conn, device, at).await
}

/// Where the launch `launch` of `account` went, when the hub admitted it: the hub (`None`) or a
/// node and its folder. A retry of a start on any device goes there again (THR-291).
pub(in crate::fleet) async fn launch_place(
    db: &PgPool,
    account: Uuid,
    launch: Uuid,
) -> Result<Option<Option<(Uuid, String)>>, Error> {
    let row: Option<(Option<Uuid>, String)> = sqlx::query_as(
        "SELECT device_id, folder FROM agent_threads.launches \
         WHERE account_id = $1 AND launch_id = $2",
    )
    .bind(account)
    .bind(launch)
    .fetch_optional(db)
    .await?;
    Ok(row.map(|(device, folder)| device.map(|device| (device, folder))))
}

/// The thread that the node bound to `launch` of `account`, also after the thread ended, when its
/// receipt names none. `None` when the person withdrew the sharing or removed the device.
pub(in crate::fleet) async fn launch_thread(
    db: impl PgExecutor<'_>,
    account: Uuid,
    launch: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT thread_id FROM agent_threads.launches \
         WHERE account_id = $1 AND launch_id = $2 AND thread_id IS NOT NULL \
           AND NOT withdrawn AND device_removed_at IS NULL",
    )
    .bind(account)
    .bind(launch)
    .fetch_optional(db)
    .await
}

pub(in crate::fleet) async fn local_models(
    db: &PgPool,
    owner: Owner,
) -> Result<Vec<String>, Error> {
    let ids = sqlx::query_scalar(
        "SELECT offers.local_models FROM agent_threads.start_offers offers
         JOIN devices.devices device ON device.id = offers.device_id AND device.metrics_source = 'daemon'
         JOIN metrics.daemons enrolled ON enrolled.device_id = device.id
         LEFT JOIN jobs.machines work ON work.device_id = device.id
         CROSS JOIN (SELECT clock_timestamp() AS at) clock
         WHERE offers.account_id = $1 AND offers.device_id = $2 AND offers.enabled
           AND offers.expires_at > clock.at AND enrolled.expires_at > clock.at
           AND NOT COALESCE(work.off_by_operator OR work.off_until > clock.at, false)",
    )
    .bind(owner.account)
    .bind(owner.device)
    .fetch_optional(db)
    .await?;
    Ok(ids.unwrap_or_default())
}
