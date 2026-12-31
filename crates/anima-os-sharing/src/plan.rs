//! What must run: the shares, their people and the place where they are open.
//!
//! It is a pure function of the record, the folders and the network, so a start of the server, a
//! change by a person and a change of a folder all end in the same state.
pub mod gate;
pub mod samba;

use std::{collections::BTreeMap, path::PathBuf};

use anima_os_folders::known::Known;
use uuid::Uuid;

use crate::{
    names,
    network::Place,
    people::{Person, Right, password::Key},
};

#[derive(Debug, PartialEq)]
pub struct Plan {
    pub place: Place,
    pub accounts: Vec<Account>,
    pub shares: Vec<Share>,
}

/// A person who may open something.
#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub slot: u8,
    pub name: String,
    pub key: Key,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Share {
    pub id: Uuid,
    pub name: String,
    pub files: PathBuf,
    /// Never empty: Samba opens a share that names nobody to everybody.
    pub people: BTreeMap<u8, Right>,
}

/// Whether a folder can be open on the network now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fitness {
    Ready,
    Removed,
    BadName,
}

pub fn fitness(folder: &Known, all: &[Known]) -> Fitness {
    if folder.removed {
        return Fitness::Removed;
    }
    let key = names::key(&folder.name);
    // Samba makes one share of two sections whose names are the same to it, with the people of one
    // and the files of the other.
    let mut others = all.iter().filter(|other| other.id != folder.id);
    let taken = others.any(|other| !other.removed && names::key(&other.name) == key);
    if taken || !names::is_for_a_share(&folder.name) {
        Fitness::BadName
    } else {
        Fitness::Ready
    }
}

/// The shares that somebody may open.
pub fn shares(people: &[Person], folders: &[Known]) -> Vec<Share> {
    let ready = |folder: &&Known| fitness(folder, folders) == Fitness::Ready;
    let shares = folders.iter().filter(ready).map(|folder| {
        let granted = people.iter().filter_map(|person| {
            let mut grants = person.folders.iter();
            let grant = grants.find(|grant| grant.id == folder.id)?;
            Some((person.slot, grant.right))
        });
        Share {
            id: folder.id,
            name: folder.name.clone(),
            files: folder.files.clone(),
            people: granted.collect(),
        }
    });
    shares.filter(|share| !share.people.is_empty()).collect()
}

impl Plan {
    pub fn new(place: Place, shares: Vec<Share>, people: &[Person]) -> Self {
        let opens = |person: &&Person| {
            let mut shares = shares.iter();
            shares.any(|share| share.people.contains_key(&person.slot))
        };
        let accounts = people.iter().filter(opens).map(|person| Account {
            slot: person.slot,
            name: person.name.clone(),
            key: person.key.clone(),
        });
        Self {
            accounts: accounts.collect(),
            place,
            shares,
        }
    }

    /// Whether this plan takes nothing away from `old`, so that open connections can stay.
    pub fn only_adds_to(&self, old: &Self) -> bool {
        let kept = |share: &Share| {
            let mut new = self.shares.iter();
            new.any(|new| {
                (&new.name, &new.files) == (&share.name, &share.files)
                    && (share.people.iter())
                        .all(|(slot, right)| new.people.get(slot) == Some(right))
            })
        };
        self.place == old.place
            && old
                .accounts
                .iter()
                .all(|known| self.accounts.contains(known))
            && old.shares.iter().all(kept)
    }
}
