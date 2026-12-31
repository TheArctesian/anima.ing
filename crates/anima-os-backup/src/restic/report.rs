//! The JSON that restic writes, from the "JSON output" part of its scripting page
//! (<https://restic.readthedocs.io/en/stable/075_scripting.html>). It says that a field with its
//! default value may be left out and that new messages may appear, so both are allowed here.
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::thing::CopyId;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Progress {
    pub done: u64,
    /// Unknown until restic has counted the files.
    pub total: Option<u64>,
}

/// A copy that is now stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Copied {
    pub copy: CopyId,
    pub files: u64,
    pub bytes: u64,
    /// The new bytes that this copy added to the place.
    pub added: u64,
    /// The bytes of the contents that are new or different since the copy before.
    pub changed: u64,
    /// The files that restic named as unreadable. A whole path that is missing makes the copy
    /// incomplete too, but restic does not count it.
    pub unreadable: u64,
    pub complete: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StoredCopy {
    pub copy: CopyId,
    pub at: DateTime<FixedOffset>,
    pub tags: Vec<String>,
    pub paths: Vec<String>,
    /// Absent in a copy that an old restic made.
    pub files: Option<u64>,
    pub bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub name: String,
    pub path: String,
    #[serde(rename(deserialize = "type"))]
    pub kind: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Page {
    pub entries: Vec<Entry>,
    pub more: bool,
}

/// What a restore left on the disk: files and links, no folders.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Restored {
    pub files: u64,
    pub bytes: u64,
}

#[derive(Deserialize)]
struct Kind {
    message_type: String,
}

/// The message on this line, when it is of the named kind and has the shape of `T`.
pub(crate) fn message<T: DeserializeOwned>(line: &[u8], kind: &str) -> Option<T> {
    let found: Kind = serde_json::from_slice(line).ok()?;
    (found.message_type == kind)
        .then(|| serde_json::from_slice(line).ok())
        .flatten()
}

pub(crate) fn is_error(line: &[u8]) -> bool {
    message::<serde::de::IgnoredAny>(line, "error").is_some()
}

#[derive(Deserialize)]
#[serde(default)]
#[derive(Default)]
struct Status {
    total_bytes: u64,
    bytes_done: u64,
    bytes_restored: u64,
}

pub(crate) fn progress(line: &[u8]) -> Option<Progress> {
    let status: Status = message(line, "status")?;
    Some(Progress {
        done: status.bytes_done.max(status.bytes_restored),
        total: (status.total_bytes > 0).then_some(status.total_bytes),
    })
}

#[derive(Deserialize)]
pub(crate) struct CopySummary {
    pub snapshot_id: CopyId,
    #[serde(default)]
    pub total_files_processed: u64,
    #[serde(default)]
    pub total_bytes_processed: u64,
    #[serde(default)]
    pub data_added_packed: u64,
    #[serde(default)]
    pub data_added: u64,
}

#[derive(Deserialize)]
pub(crate) struct CheckSummary {
    #[serde(default)]
    pub num_errors: u64,
}

#[derive(Deserialize)]
pub(crate) struct Initialized {
    pub id: String,
}

#[derive(Deserialize)]
struct Totals {
    #[serde(default)]
    total_files_processed: u64,
    #[serde(default)]
    total_bytes_processed: u64,
}

#[derive(Deserialize)]
struct Snapshot {
    id: CopyId,
    time: DateTime<FixedOffset>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    paths: Vec<String>,
    summary: Option<Totals>,
}

pub(crate) fn snapshots(line: &[u8]) -> Option<Vec<StoredCopy>> {
    let found: Vec<Snapshot> = serde_json::from_slice(line).ok()?;
    Some(
        found
            .into_iter()
            .map(|snapshot| StoredCopy {
                copy: snapshot.id,
                at: snapshot.time,
                tags: snapshot.tags,
                paths: snapshot.paths,
                files: snapshot
                    .summary
                    .as_ref()
                    .map(|all| all.total_files_processed),
                bytes: snapshot
                    .summary
                    .as_ref()
                    .map(|all| all.total_bytes_processed),
            })
            .collect(),
    )
}
