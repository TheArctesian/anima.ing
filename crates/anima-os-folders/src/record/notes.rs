//! What the server did with restore points by itself, for the person who asks later.
//!
//! It is a file of its own, because an older system refuses a folder record with a new field. No
//! folder and no point depends on it, so a damaged one starts again empty.
#[cfg(test)]
mod tests;

use crate::{Error, Result};
use anima_os_maintenance::durable;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, Read as _},
    path::Path,
};
use uuid::Uuid;

const MAX_BYTES: u64 = 1 << 20;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Notes {
    pub room: Room,
    pub folders: BTreeMap<Uuid, Days>,
    /// The points of copies that the daily work saw.
    pub copies: BTreeMap<Uuid, Seen>,
}

/// On how many days the daily work saw something. A jump of the clock is one day at most.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Seen {
    pub last_day: Option<u64>,
    pub days: u32,
}

/// How far the server is with making room.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Room {
    pub state: State,
    pub since: Option<u64>,
    pub removing: Option<Removing>,
    /// What the last removals gave back, since the server began to make room.
    pub freed: Vec<u64>,
    /// When a deleted volume of someone else was first seen to wait.
    pub others_since: Option<u64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    #[default]
    Enough,
    Removing,
    /// Space is low, and what fills the drive is not in the restore points.
    OtherFiles,
    /// Space is low, and what fills the drive is in restore points that the server keeps: the
    /// newest ones, or those of a person.
    KeptPoints,
    /// Space is low, and no point is left that the server may remove by itself.
    NoMorePoints,
}

/// A point that goes now. Written before the first step, so that a stop loses no fact.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Removing {
    pub folder: Uuid,
    pub point: Uuid,
    /// The number of its volume.
    pub volume: u64,
    pub at: u64,
    pub free_before: u64,
    pub alone: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Days {
    pub missed: Option<Missed>,
    pub removed_for_space: u32,
    pub removed_for_space_at: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Missed {
    pub code: Why,
    /// Absent when no time server had set the clock.
    pub at: Option<u64>,
}

/// Why a day has no point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    Busy,
    Copying,
    ClockNotSet,
    NoSpace,
    Missing,
    Failed,
}

impl Seen {
    pub fn count(&mut self, day: u64) {
        if self.last_day.is_some_and(|last| day > last) {
            self.days += 1;
        }
        self.last_day = Some(day);
    }
}

impl Notes {
    pub fn load(path: &Path) -> Self {
        read(path).unwrap_or_else(|error| {
            if !matches!(&error, Error::Io(error) if error.kind() == io::ErrorKind::NotFound) {
                eprintln!("anima-os-folders: the notes of the daily run start again: {error}");
            }
            Self::default()
        })
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        Ok(durable::replace(path, &serde_json::to_vec(self)?, 0o600)?)
    }

    pub fn days(&self, folder: Uuid) -> Days {
        self.folders.get(&folder).cloned().unwrap_or_default()
    }

    pub fn count_removed(&mut self, folder: Uuid, at: u64) {
        let days = self.folders.entry(folder).or_default();
        days.removed_for_space += 1;
        days.removed_for_space_at = Some(at);
    }
}

fn read(path: &Path) -> Result<Notes> {
    let mut bytes = Vec::new();
    File::open(path)?.take(MAX_BYTES).read_to_end(&mut bytes)?;
    Ok(serde_json::from_slice(&bytes)?)
}
