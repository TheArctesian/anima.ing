//! The one record of the people, of their folders and of the home network.
pub mod password;
#[cfg(test)]
mod tests;

use std::{
    fs::File,
    io::{self, Read as _},
    path::Path,
};

use anima_os_maintenance::durable;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{Error, Result, names, network::Home, request::EarlierRecord};
use password::Key;

const SCHEMA: u32 = 1;
pub const MAX_BYTES: u64 = 4 << 20;
/// The accounts that `os/modules/sharing.nix` declares.
pub const SLOTS: std::ops::RangeInclusive<u8> = 1..=32;
/// The changes that a caller can send a second time.
const KEPT_CHANGES: usize = 64;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Record {
    schema: u32,
    /// The network that a person chose. Nothing is shared on another one.
    pub home: Option<Home>,
    pub people: Vec<Person>,
    changes: Vec<Change>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Person {
    pub id: Uuid,
    pub name: String,
    /// The number of the account of the system that stands for the person in Samba.
    pub slot: u8,
    pub key: Key,
    pub folders: Vec<Grant>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Grant {
    /// The folder.
    pub id: Uuid,
    pub right: Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Right {
    Read,
    Write,
}

/// A change that is done, for a caller that lost the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Change {
    pub request_id: Uuid,
    pub action: Action,
    pub person: Option<Uuid>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Action {
    AddPerson,
    SetPassword,
    SetFolders,
    RemovePerson,
    SetNetwork,
    RestorePeople,
}

impl Default for Record {
    fn default() -> Self {
        Self {
            schema: SCHEMA,
            home: None,
            people: Vec::new(),
            changes: Vec::new(),
        }
    }
}

impl Record {
    /// An absent record is a new server. A damaged one is an error, so that no later change
    /// replaces it with an empty list.
    pub fn load(path: &Path) -> Result<Self> {
        let file = match File::open(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            file => file?,
        };
        let mut bytes = Vec::new();
        file.take(MAX_BYTES).read_to_end(&mut bytes)?;
        let record: Self = serde_json::from_slice(&bytes).map_err(|_| Error::Damaged)?;
        if record.is_sound() {
            Ok(record)
        } else {
            Err(Error::Damaged)
        }
    }

    /// The record of another server, from a backup.
    ///
    /// # Errors
    /// One part of it is not as this program writes it. A newer version can mean something else by
    /// the rest, so nothing of it is used.
    pub fn earlier(record: &EarlierRecord) -> Result<Self> {
        let record: Self = serde_json::from_str(&record.0).map_err(|_| Error::BadCopy)?;
        let mut folders = record.people.iter().map(|person| &person.folders);
        let once = folders.all(|folders| {
            let mut ids: Vec<_> = folders.iter().map(|grant| grant.id).collect();
            ids.sort_unstable();
            ids.windows(2).all(|two| two[0] != two[1])
        });
        (record.is_sound() && once)
            .then_some(record)
            .ok_or(Error::BadCopy)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let bytes = serde_json::to_vec(self).map_err(|_| Error::Damaged)?;
        Ok(durable::replace(path, &bytes, 0o600)?)
    }

    /// Two people with one account would have the access of each other.
    fn is_sound(&self) -> bool {
        let mut slots: Vec<_> = self.people.iter().map(|person| person.slot).collect();
        slots.sort_unstable();
        slots.dedup();
        self.schema == SCHEMA
            && slots.len() == self.people.len()
            && slots.iter().all(|slot| SLOTS.contains(slot))
            && (self.people.iter()).all(|person| names::is_for_a_person(&person.name))
    }

    pub fn person(&self, id: Uuid) -> Result<&Person> {
        let found = self.people.iter().find(|person| person.id == id);
        found.ok_or(Error::NotFound)
    }

    pub fn person_mut(&mut self, id: Uuid) -> Result<&mut Person> {
        let found = self.people.iter_mut().find(|person| person.id == id);
        found.ok_or(Error::NotFound)
    }

    /// Add a person with a free account.
    pub fn add(&mut self, name: String, key: Key, folders: Vec<Grant>) -> Result<Uuid> {
        if !names::is_for_a_person(&name) {
            return Err(Error::BadName);
        }
        let wanted = names::key(&name);
        if (self.people.iter()).any(|person| names::key(&person.name) == wanted) {
            return Err(Error::NameTaken);
        }
        let taken = |slot: &u8| self.people.iter().any(|person| person.slot == *slot);
        let slot = SLOTS.into_iter().find(|slot| !taken(slot));
        let slot = slot.ok_or(Error::TooMany)?;
        let id = Uuid::now_v7();
        self.people.push(Person {
            id,
            name,
            slot,
            key,
            folders,
        });
        Ok(id)
    }

    /// The change that an earlier request with the same identifier made.
    ///
    /// # Errors
    /// The identifier belongs to a change of another kind or of another person.
    pub fn done(&self, wanted: Change) -> Result<Option<Change>> {
        let mut changes = self.changes.iter();
        let Some(done) = changes.find(|done| done.request_id == wanted.request_id) else {
            return Ok(None);
        };
        // A person who is added has an identifier only after the change.
        if done.action != wanted.action || wanted.person.is_some() && done.person != wanted.person {
            return Err(Error::BadRequest(
                "Another change has this request identifier.",
            ));
        }
        Ok(Some(*done))
    }

    pub fn note(&mut self, change: Change) {
        self.changes.push(change);
        let old = self.changes.len().saturating_sub(KEPT_CHANGES);
        self.changes.drain(..old);
    }
}
