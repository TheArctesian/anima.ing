//! The copies of the stand-in for restic, and the faults that a test plans for it.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    hash::{DefaultHasher, Hash as _, Hasher as _},
    path::Path,
};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Store {
    /// The user of each key, by its identifier, with its password.
    pub keys: BTreeMap<String, (String, String)>,
    pub copies: Vec<Stored>,
    /// Contents that no longer read as they were written.
    pub damaged: BTreeSet<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stored {
    pub id: String,
    pub time: DateTime<Utc>,
    pub tags: Vec<String>,
    pub paths: Vec<String>,
    pub files: BTreeMap<String, String>,
}

impl Stored {
    pub fn has(&self, tag: &str) -> bool {
        self.tags.iter().any(|known| known == tag)
    }
}

pub fn contents(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

impl Store {
    pub fn read(folder: &Path) -> Option<Self> {
        serde_json::from_slice(&fs::read(folder.join("store")).ok()?).ok()
    }

    pub fn write(&self, folder: &Path) {
        let new = folder.join("store.new");
        fs::write(&new, serde_json::to_vec(self).unwrap()).unwrap();
        fs::rename(new, folder.join("store")).unwrap();
    }

    /// Whether a restore of this copy finds only good contents.
    pub fn reads(&self, copy: &Stored) -> bool {
        let mut files = copy.files.values();
        files.all(|text| !self.damaged.contains(&contents(text)))
    }
}

/// What goes wrong with a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fault {
    /// It ends before it did anything.
    Before,
    /// It did its work and nobody hears of it.
    After,
    Full,
    Busy,
    AwayBefore,
    AwayAfter,
}

/// The fault of a later command, and how many commands come before it.
pub fn plan(bin: &Path, fault: Option<(u64, Fault)>) {
    fs::write(bin.join("fault"), serde_json::to_vec(&fault).unwrap()).unwrap();
}

pub fn planned(bin: &Path) -> Option<Fault> {
    let text = fs::read(bin.join("fault")).ok()?;
    let (before, fault): (u64, Fault) = serde_json::from_slice::<Option<_>>(&text).ok()??;
    plan(bin, before.checked_sub(1).map(|before| (before, fault)));
    (before == 0).then_some(fault)
}
