//! The SQL of `devices.keep_awake`.

use daemon_core::wire::{KeepAwakeMode, KeepAwakeState};
use serde::{Serialize, de::DeserializeOwned};
use sqlx::{PgConnection, PgPool};

use super::KeepAwake;
use crate::ids::DeviceId;

type Row = (DeviceId, Option<String>, Option<String>, bool);

/// The column holds the word of K8, so a word that it does not know is a fault of the row.
fn read_word<T: DeserializeOwned>(word: Option<String>) -> sqlx::Result<Option<T>> {
    word.map(|word| serde_json::from_value(word.into()))
        .transpose()
        .map_err(|error| sqlx::Error::Decode(error.into()))
}

fn word<T: Serialize>(value: Option<T>) -> sqlx::Result<Option<String>> {
    value
        .map(|value| serde_json::to_value(value).and_then(serde_json::from_value))
        .transpose()
        .map_err(|error| sqlx::Error::Encode(error.into()))
}

fn setting((device, mode, state, hosts_applications): Row) -> sqlx::Result<(DeviceId, KeepAwake)> {
    let setting = KeepAwake {
        chosen: read_word(mode)?,
        state: read_word(state)?,
        hosts_applications,
    };
    Ok((device, setting))
}

/// A device with no row has the default.
pub(in crate::fleet::devices) async fn of(
    db: &PgPool,
    devices: &[DeviceId],
) -> sqlx::Result<Vec<(DeviceId, KeepAwake)>> {
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT device_id, mode, state, hosts_applications FROM devices.keep_awake \
         WHERE device_id = ANY($1)",
    )
    .bind(devices)
    .fetch_all(db)
    .await?;
    rows.into_iter().map(setting).collect()
}

pub(in crate::fleet::devices) async fn choose(
    conn: &mut PgConnection,
    device: DeviceId,
    mode: Option<KeepAwakeMode>,
) -> sqlx::Result<KeepAwake> {
    let row: Row = sqlx::query_as(
        "INSERT INTO devices.keep_awake (device_id, mode) VALUES ($1, $2) \
         ON CONFLICT (device_id) DO UPDATE SET mode = $2 \
         RETURNING device_id, mode, state, hosts_applications",
    )
    .bind(device)
    .bind(word(mode)?)
    .fetch_one(conn)
    .await?;
    Ok(setting(row)?.1)
}

/// Keeps what a batch said and whether the device hosts applications now. Returns the mode for
/// the answer; `None` for a daemon that sent no state, because it does not take the setting.
pub(crate) async fn record(
    conn: &mut PgConnection,
    device: DeviceId,
    (state, hosts_applications): (Option<KeepAwakeState>, bool),
) -> sqlx::Result<Option<KeepAwakeMode>> {
    let text = word(state)?;
    // Most batches change nothing, so they write nothing.
    sqlx::query(
        "INSERT INTO devices.keep_awake AS kept (device_id, state, hosts_applications) \
         SELECT $1, $2, $3 WHERE $2::text IS NOT NULL OR $3 \
            OR EXISTS (SELECT FROM devices.keep_awake WHERE device_id = $1) \
         ON CONFLICT (device_id) DO UPDATE SET state = $2, hosts_applications = $3 \
         WHERE (kept.state, kept.hosts_applications) IS DISTINCT FROM ($2, $3)",
    )
    .bind(device)
    .bind(text)
    .bind(hosts_applications)
    .execute(&mut *conn)
    .await?;
    if state.is_none() {
        return Ok(None);
    }
    let chosen: Option<Option<String>> =
        sqlx::query_scalar("SELECT mode FROM devices.keep_awake WHERE device_id = $1")
            .bind(device)
            .fetch_optional(conn)
            .await?;
    let setting = KeepAwake {
        chosen: read_word(chosen.flatten())?,
        state,
        hosts_applications,
    };
    Ok(Some(setting.effective()))
}
