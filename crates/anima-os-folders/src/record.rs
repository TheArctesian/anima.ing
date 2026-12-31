//! The one record of the folders and of who may open them.
pub mod notes;
#[cfg(test)]
mod tests;

use crate::{Error, Result};
use anima_os_maintenance::durable;
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{self, Read as _},
    path::Path,
};
use uuid::Uuid;

const SCHEMA: u32 = 1;
const MAX_BYTES: u64 = 4 << 20;
const MAX_FOLDERS: usize = 100;
const MAX_ACCESS: usize = 64;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Record {
    schema: u32,
    pub folders: Vec<Folder>,
    /// Always empty: `anima-os-sharing` keeps the people and their folders in a record of its own.
    pub people: Vec<Person>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Person {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Folder {
    pub id: Uuid,
    pub name: String,
    pub limit_bytes: u64,
    /// Absent when no time server had set the clock.
    pub created_at: Option<u64>,
    pub removed: Option<Removed>,
    /// Another folder can hold the same bytes, since a restore.
    pub shares_bytes: bool,
    pub access: Vec<Access>,
    pub points: Vec<Point>,
    /// The request that made the folder, for a caller that lost the answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<Uuid>,
}

/// The time in Removed is a count of days that the server saw, not a difference of dates: one
/// wrong date then moves the end by one day at most.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Removed {
    pub at: Option<u64>,
    pub last_day: Option<u64>,
    pub days: u32,
    /// Written before the first thing is erased. The rest is never a whole folder again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub erase_began: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Access {
    pub who: Who,
    pub right: Right,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Who {
    App(String),
    Person(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Right {
    Read,
    Write,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Point {
    pub id: Uuid,
    pub created_at: Option<u64>,
    pub kind: PointKind,
    /// False when the folder held a separate Btrfs volume, which no snapshot includes.
    pub complete: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PointKind {
    Manual,
    Daily,
    /// Only for a copy that runs now. The backup removes it, and no person sees it.
    Temporary,
}

impl Default for Record {
    fn default() -> Self {
        Self {
            schema: SCHEMA,
            folders: Vec::new(),
            people: Vec::new(),
        }
    }
}

impl Record {
    /// An absent record is a new server. A damaged one is an error, so that no later write
    /// replaces it with an empty list.
    pub fn load(path: &Path) -> Result<Self> {
        let file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error.into()),
        };
        let mut bytes = Vec::new();
        file.take(MAX_BYTES).read_to_end(&mut bytes)?;
        let record: Self = serde_json::from_slice(&bytes)?;
        if record.schema != SCHEMA {
            return Err(Error::BadRequest(
                "A newer version of Anima OS wrote the folder record.",
            ));
        }
        Ok(record)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        Ok(durable::replace(path, &serde_json::to_vec(self)?, 0o600)?)
    }

    pub fn folder(&self, id: Uuid) -> Result<&Folder> {
        let found = self.folders.iter().find(|folder| folder.id == id);
        found.ok_or(Error::NotFound)
    }

    pub fn folder_mut(&mut self, id: Uuid) -> Result<&mut Folder> {
        let found = self.folders.iter_mut().find(|folder| folder.id == id);
        found.ok_or(Error::NotFound)
    }

    /// A folder that is not in Removed.
    pub fn active(&self, id: Uuid) -> Result<&Folder> {
        let folder = self.folder(id)?;
        if folder.removed.is_some() {
            return Err(Error::InUse(
                "The folder is in Removed. Put it back before you change it.",
            ));
        }
        Ok(folder)
    }

    pub fn removed(&self, id: Uuid) -> Result<&Folder> {
        let folder = self.folder(id)?;
        if folder.removed.is_none() {
            return Err(Error::InUse("The folder is not in Removed."));
        }
        Ok(folder)
    }

    pub fn add(&mut self, folder: Folder) -> Result<()> {
        if self.folders.len() >= MAX_FOLDERS {
            return Err(Error::TooMany("The server holds at most 100 folders."));
        }
        self.require_free_name(&folder.name, folder.id)?;
        self.folders.push(folder);
        Ok(())
    }

    /// Names differ by more than case, because Windows and macOS see "Films" and "films" as one.
    pub fn require_free_name(&self, name: &str, own: Uuid) -> Result<()> {
        require_name(name)?;
        let wanted = name.to_lowercase();
        let taken = self.folders.iter().any(|folder| {
            folder.id != own && folder.removed.is_none() && folder.name.to_lowercase() == wanted
        });
        if taken { Err(Error::NameTaken) } else { Ok(()) }
    }

    pub fn set_access(&mut self, id: Uuid, who: Who, right: Option<Right>) -> Result<()> {
        self.active(id)?;
        match &who {
            Who::App(app) => require_app(app)?,
            Who::Person(person) if self.people.iter().any(|known| &known.id == person) => (),
            Who::Person(_) => return Err(Error::NotFound),
        }
        let folder = self.folder_mut(id)?;
        folder.access.retain(|access| access.who != who);
        if let Some(right) = right {
            if folder.access.len() >= MAX_ACCESS {
                return Err(Error::BadRequest("The folder has too many access entries."));
            }
            folder.access.push(Access { who, right });
        }
        Ok(())
    }
}

impl Removed {
    /// One more than the 30 days of the promise, which covers one wrong date.
    const COUNTED_DAYS: u32 = 31;

    /// Count `day` when it is new. A date that went back starts the count again from there.
    pub fn count(&mut self, day: u64) {
        if self.last_day.is_some_and(|last| day > last) {
            self.days += 1;
        }
        self.last_day = Some(day);
    }

    pub fn is_over(&self) -> bool {
        self.days >= Self::COUNTED_DAYS
    }
}

impl Folder {
    /// The new bytes that the folder may still ask from the drive. While a point of a person or
    /// another folder holds the same bytes, a new version of a file frees none.
    pub fn promised(&self, used: Option<u64>) -> u64 {
        // A temporary point is gone soon, and daily points go when space is low.
        let by_a_person = |point: &Point| point.kind == PointKind::Manual;
        let shared = self.shares_bytes || self.points.iter().any(by_a_person);
        let freed = if shared { 0 } else { used.unwrap_or(0) };
        self.limit_bytes.saturating_sub(freed)
    }

    /// The points that a person can see and restore from.
    pub fn kept_points(&self) -> impl Iterator<Item = &Point> {
        let all = self.points.iter();
        all.filter(|point| point.kind != PointKind::Temporary)
    }

    pub fn point(&self, id: Uuid) -> Result<&Point> {
        let found = self.points.iter().find(|point| point.id == id);
        found.ok_or(Error::NotFound)
    }

    pub fn confirm(&self, typed: &str) -> Result<()> {
        if self.name == typed {
            Ok(())
        } else {
            Err(Error::NotConfirmed)
        }
    }

    pub fn erase_began(&self) -> bool {
        let removed = self.removed.as_ref();
        removed.is_some_and(|removed| removed.erase_began)
    }

    pub fn has_apps(&self) -> bool {
        let mut access = self.access.iter();
        access.any(|access| matches!(access.who, Who::App(_)))
    }
}

/// The name becomes a share name later, so it keeps the characters that Windows accepts.
fn require_name(name: &str) -> Result<()> {
    let length = name.chars().count();
    let refused = |letter: char| letter.is_control() || "/\\:*?\"<>|[];,=+%".contains(letter);
    if !(1..=64).contains(&length)
        || name.trim() != name
        || name.starts_with('.')
        || name.ends_with(['.', '$'])
        || name.chars().any(refused)
    {
        return Err(Error::BadRequest(
            "Choose a name of 1 to 64 characters with no special signs.",
        ));
    }
    Ok(())
}

fn require_app(app: &str) -> Result<()> {
    let allowed = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    if (1..=63).contains(&app.len()) && app.bytes().all(allowed) && !app.starts_with('-') {
        Ok(())
    } else {
        Err(Error::BadRequest("The application name is not valid."))
    }
}
