//! The SQL of `devices.screen_sharing_setups` (K2 0132) and the VNC settings that a setup turns
//! on (LVS-001). The table holds no password.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::{
    fleet::devices::{
        Error,
        screen_sharing::{SCREEN_SHARING_PORT, ScreenSharingSetup, SetupState},
    },
    ids::DeviceId,
};

const COLUMNS: &str = "device_id, request_id, state, requested_at, finished_at, message";

#[derive(sqlx::FromRow)]
pub(in crate::fleet::devices) struct SetupRow {
    pub(in crate::fleet::devices) device_id: DeviceId,
    request_id: Uuid,
    state: String,
    requested_at: DateTime<Utc>,
    finished_at: Option<DateTime<Utc>>,
    message: Option<String>,
}

impl SetupRow {
    pub(in crate::fleet::devices) fn into_setup(self) -> Result<ScreenSharingSetup, Error> {
        let state = SetupState::from_text(&self.state).ok_or_else(|| {
            Error::Database(sqlx::Error::Decode(
                "an unknown screen-sharing setup state".into(),
            ))
        })?;
        Ok(ScreenSharingSetup {
            request: self.request_id,
            state,
            requested_at: self.requested_at,
            finished_at: self.finished_at,
            message: self.message,
        })
    }
}

/// Replaces the device's setup with a new pending request.
pub(in crate::fleet::devices) async fn request(
    conn: &mut PgConnection,
    device: DeviceId,
    (request, now): (Uuid, DateTime<Utc>),
) -> Result<ScreenSharingSetup, Error> {
    let query = format!(
        "INSERT INTO devices.screen_sharing_setups (device_id, request_id, state, requested_at) \
         VALUES ($1, $2, 'pending', $3) \
         ON CONFLICT (device_id) DO UPDATE SET request_id = $2, state = 'pending', \
             requested_at = $3, finished_at = NULL, message = NULL \
         RETURNING {COLUMNS}"
    );
    sqlx::query_as::<_, SetupRow>(&query)
        .bind(device)
        .bind(request)
        .bind(now)
        .fetch_one(conn)
        .await?
        .into_setup()
}

/// The setups of the given devices, one query.
pub(in crate::fleet::devices) async fn setups<'e>(
    db: impl PgExecutor<'e>,
    devices: &[DeviceId],
) -> Result<Vec<SetupRow>, Error> {
    let query =
        format!("SELECT {COLUMNS} FROM devices.screen_sharing_setups WHERE device_id = ANY($1)");
    Ok(sqlx::query_as(&query).bind(devices).fetch_all(db).await?)
}

/// The device's setup, locked until the transaction ends, so two reports finish it once.
pub(in crate::fleet::devices) async fn locked(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<Option<ScreenSharingSetup>, Error> {
    let query = format!(
        "SELECT {COLUMNS} FROM devices.screen_sharing_setups WHERE device_id = $1 FOR UPDATE"
    );
    sqlx::query_as::<_, SetupRow>(&query)
        .bind(device)
        .fetch_optional(conn)
        .await?
        .map(SetupRow::into_setup)
        .transpose()
}

/// The request ID of the device's pending setup, if it has one.
pub(in crate::fleet::devices) async fn pending<'e>(
    db: impl PgExecutor<'e>,
    device: DeviceId,
) -> Result<Option<Uuid>, Error> {
    Ok(sqlx::query_scalar(
        "SELECT request_id FROM devices.screen_sharing_setups \
         WHERE device_id = $1 AND state = 'pending'",
    )
    .bind(device)
    .fetch_optional(db)
    .await?)
}

pub(in crate::fleet::devices) async fn finish(
    conn: &mut PgConnection,
    device: DeviceId,
    (state, message, now): (SetupState, &str, DateTime<Utc>),
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE devices.screen_sharing_setups SET state = $2, message = $3, finished_at = $4 \
         WHERE device_id = $1",
    )
    .bind(device)
    .bind(state.as_str())
    .bind(message)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// VNC on, on port 5900, with no user name (LVS-001).
pub(in crate::fleet::devices) async fn turn_on_vnc(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE devices.vnc_settings SET enabled = true, port = $2, username = NULL \
         WHERE device_id = $1",
    )
    .bind(device)
    .bind(i32::from(SCREEN_SHARING_PORT))
    .execute(conn)
    .await?;
    Ok(())
}

/// Whether the device has a daemon whose token has not expired (K8 Section 3).
pub(in crate::fleet::devices) async fn daemon_enrolled(
    conn: &mut PgConnection,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM metrics.daemons WHERE device_id = $1 AND expires_at > $2)",
    )
    .bind(device)
    .bind(now)
    .fetch_one(conn)
    .await?)
}
