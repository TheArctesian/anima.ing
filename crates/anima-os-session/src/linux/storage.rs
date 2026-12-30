//! What the owners of the drives and the folders keep. The readings come from their timers, so no
//! read here wakes a drive.
use super::{Error, Result, command, owner::or_null, session::DiskHealth};
use chrono::{TimeDelta, Utc};
use serde::Deserialize;
use serde_json::Value;

pub mod age;
#[cfg(test)]
mod tests;

use age::Age;

const STORAGE: &str = "/run/current-system/sw/bin/anima-os-storage";
const FOLDERS: &str = "/run/current-system/sw/bin/anima-os-folders";

/// What this console reads from the saved report of the drives.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveReport {
    schema: u8,
    pub read_at: String,
    pub drives: Vec<DriveReading>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveReading {
    pub id: String,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub bytes: Option<u64>,
    pub role: Role,
    pub health: DiskHealth,
    /// When the health was read. A sleeping drive keeps its earlier reading.
    pub health_at: Option<String>,
    pub temperature_c: Option<i64>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    Data,
    Unused,
    Missing,
}

#[derive(Deserialize)]
struct Usage {
    schema: u8,
    #[serde(rename = "total")]
    _total: u64,
    #[serde(rename = "free")]
    _free: u64,
    #[serde(rename = "kinds")]
    _kinds: Vec<Share>,
}

#[derive(Deserialize)]
struct Share {
    #[serde(rename = "kind")]
    _kind: String,
    #[serde(rename = "bytes")]
    _bytes: u64,
}

pub async fn dispatch(operation: &str, args: &Value) -> Result<Value> {
    empty(args)?;
    match operation {
        "data-volumes" => data_volumes().await,
        "drives" => drives(saved("drives").await?),
        "usage" => usage(saved("usage").await?),
        "folders" => {
            let reply = command::json_reply(FOLDERS, &["list"], 10).await;
            folders(reply.map_err(|_| UNAVAILABLE_FOLDERS)?)
        }
        _ => Err(Error::Refused("Unsupported storage operation.")),
    }
}

pub async fn data_volumes() -> Result<Value> {
    let snapshot = command::run(STORAGE, &["inventory"], None, 10)
        .await
        .map_err(|_| Error::Refused("Data volume status is unavailable."))?;
    Ok(serde_json::from_str(&snapshot)?)
}

/// The last saved report, or `None` before the first one.
pub async fn saved_drives() -> Result<Option<DriveReport>> {
    report(&saved("drives").await?)
}

async fn saved(reading: &'static str) -> Result<Value> {
    let text = command::run(STORAGE, &[reading, "--saved"], None, 10)
        .await
        .map_err(|_| Error::Refused("The saved drive reading is unavailable."))?;
    Ok(serde_json::from_str(&text)?)
}

fn report(value: &Value) -> Result<Option<DriveReport>> {
    let report = Option::<DriveReport>::deserialize(value)
        .ok()
        .filter(|report| report.as_ref().is_none_or(|report| report.schema == 1));
    report.ok_or(UNKNOWN_READING)
}

/// The whole report with its age, or `null` before the first one.
fn drives(value: Value) -> Result<Value> {
    report(&value)?;
    aged(value, age::DRIVES_LIMIT)
}

fn usage(value: Value) -> Result<Value> {
    let usage = Option::<Usage>::deserialize(&value).map_err(|_| UNKNOWN_READING)?;
    if usage.is_some_and(|usage| usage.schema != 1) {
        return Err(UNKNOWN_READING);
    }
    aged(value, age::USAGE_LIMIT)
}

fn aged(mut value: Value, limit: TimeDelta) -> Result<Value> {
    if value.is_null() {
        return Ok(value);
    }
    let read_at = value["readAt"].as_str().unwrap_or_default();
    value["age"] = serde_json::to_value(Age::of(read_at, limit, Utc::now()))?;
    Ok(value)
}

fn folders(mut reply: Value) -> Result<Value> {
    if reply["version"] != 1 || reply["ok"] != true || !reply["data"]["folders"].is_array() {
        return Err(UNAVAILABLE_FOLDERS);
    }
    let mut data = reply["data"].take();
    or_null(&mut data["folders"], "lastPointAt");
    Ok(data)
}

const UNKNOWN_READING: Error =
    Error::Refused("The saved drive reading is not one that this console knows.");
const UNAVAILABLE_FOLDERS: Error = Error::Refused("The shared folders are unavailable.");

fn empty(args: &Value) -> Result<()> {
    if args.as_object().is_some_and(serde_json::Map::is_empty) {
        Ok(())
    } else {
        Err(Error::Refused("Invalid storage request."))
    }
}
