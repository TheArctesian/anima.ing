//! People from the backup of an earlier server. All of them come, or none.
//!
//! The record of that server gives the people and their keys. Its network, its accounts and its
//! requests stay behind. A folder counts only when the caller says which folder of this server came
//! from it, so a folder with the same name gives nobody access.
use std::collections::HashMap;

use serde_json::{Value, json};
use uuid::Uuid;

use super::{Sharing, changes::Asked};
use crate::{
    Error, Result,
    host::Host,
    people::{Action, Grant, Person, Record},
    request::{EarlierRecord, Origin},
};

/// The folders of the earlier server that came back, with their identifiers here.
struct Origins(HashMap<Uuid, Uuid>);

impl Origins {
    fn new(origins: &[Origin]) -> Result<Self> {
        let all: HashMap<_, _> = origins.iter().map(|one| (one.from, one.to)).collect();
        if all.len() == origins.len() {
            Ok(Self(all))
        } else {
            Err(Error::BadRequest("A folder is in the list two times."))
        }
    }

    fn grants_of(&self, person: &Person) -> Vec<Grant> {
        let here = |old: &Grant| {
            let id = *self.0.get(&old.id)?;
            Some(Grant { id, ..*old })
        };
        person.folders.iter().filter_map(here).collect()
    }
}

impl<H: Host> Sharing<H> {
    /// What `restore_people` would do. No key is in the answer.
    pub(super) fn preview_people(&self, old: &EarlierRecord, origins: &[Origin]) -> Result<Value> {
        let origins = Origins::new(origins)?;
        let old = Record::earlier(old)?;
        self.add_all(&old, &origins, &mut Record::default())?;
        let folder = |grant: &Grant| json!({"from": grant.id, "right": grant.right, "to": origins.0.get(&grant.id)});
        let person = |person: &Person| {
            let folders: Vec<_> = person.folders.iter().map(folder).collect();
            json!({"name": person.name, "folders": folders})
        };
        let people: Vec<_> = old.people.iter().map(person).collect();
        Ok(json!({"people": people, "present": self.record.people.len()}))
    }

    pub(super) fn restore_people(
        &mut self,
        old: &EarlierRecord,
        origins: &[Origin],
        request_id: Option<Uuid>,
    ) -> Result<Value> {
        let asked = Asked::new(Action::RestorePeople, None, request_id);
        self.change(&asked, |now, next| {
            // A mix of two lists could give a name of one the folders of the other.
            if !next.people.is_empty() {
                return Err(Error::HasPeople);
            }
            now.end_earlier_access()?;
            let origins = Origins::new(origins)?;
            now.add_all(&Record::earlier(old)?, &origins, next)?;
            Ok(None)
        })
    }

    /// Each person passes the checks of a new one and gets a new identifier and a free account.
    fn add_all(&self, old: &Record, origins: &Origins, next: &mut Record) -> Result<()> {
        for person in &old.people {
            let folders = origins.grants_of(person);
            // A folder with a name that no share can have stays closed until it has another one.
            let folders = self.grants(folders.clone(), &folders)?;
            next.add(person.name.clone(), person.key.clone(), folders)
                .map_err(|_| Error::BadCopy)?;
        }
        Ok(())
    }
}
