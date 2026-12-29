//! The places that a person chose. This file holds no key.
use std::path::Path;

use chrono::NaiveTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    answer::Access,
    durable::{self, Version},
    failure::Failure,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Config {
    version: Version,
    /// The time of the nightly copy, in the time zone of the server.
    pub at: NaiveTime,
    pub places: Vec<Chosen>,
    /// Places that a person stopped using. The server keeps its key to their copies, so that they
    /// can be chosen again.
    #[serde(default)]
    pub forgotten: Vec<Chosen>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: Version,
            at: NaiveTime::from_hms_opt(3, 0, 0).unwrap_or_default(),
            places: Vec::new(),
            forgotten: Vec::new(),
        }
    }
}

/// A place: a folder on a USB drive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Chosen {
    pub id: Uuid,
    pub name: String,
    pub file_system: String,
    pub model: Option<String>,
    pub size_bytes: Option<u64>,
    /// The folder on the drive, below `anima-backup`.
    pub folder: String,
    pub access: Access,
    pub added_at: i64,
    pub key_made_at: Option<i64>,
    /// The person typed the recovery key and it opened the copies. Until then nothing is copied.
    pub key_checked_at: Option<i64>,
    /// The name that restic gives to that key.
    pub key_checked: Option<String>,
    /// The name that restic gives to a newer recovery key that was not typed back yet.
    pub key_pending: Option<String>,
}

impl Chosen {
    pub fn copies_are_on(&self) -> bool {
        self.key_checked_at.is_some() && self.access == Access::ReadWrite
    }
}

impl Config {
    pub fn read(path: &Path) -> Result<Self, Failure> {
        durable::read(path)
    }

    pub fn write(&self, path: &Path) -> Result<(), Failure> {
        durable::write(path, self)
    }

    /// A place cannot be added in the future: its first cleanup would wait for that day. Says
    /// whether it changed something.
    pub fn drop_future(&mut self, now: i64) -> bool {
        let all = self.places.iter_mut().chain(&mut self.forgotten);
        let wrong = all.filter(|place| place.added_at > now);
        wrong.map(|place| place.added_at = now).count() > 0
    }

    pub fn place(&self, id: Uuid) -> Result<&Chosen, Failure> {
        self.places
            .iter()
            .find(|place| place.id == id)
            .ok_or(UNKNOWN)
    }

    pub fn place_mut(&mut self, id: Uuid) -> Result<&mut Chosen, Failure> {
        self.places
            .iter_mut()
            .find(|place| place.id == id)
            .ok_or(UNKNOWN)
    }
}

const UNKNOWN: Failure = Failure::refused("This backup place does not exist.");
