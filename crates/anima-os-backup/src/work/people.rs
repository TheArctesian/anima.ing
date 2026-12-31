//! The people who open shared folders on the home network, from the copy of the server settings.
//!
//! A copy holds their record beside the settings and not among them, so no list of files, no
//! restore of files and no test shows it or writes it to a drive. It goes from the copy through the
//! memory of this program to the program that shares folders, which alone reads it. The keys of the
//! passwords are in it.
use std::{fs, io};

use anima_os_jobs::StartedBy;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    Answered, Backup,
    browse::{Found, thing_of, top_of},
    running::Entered,
    sources::{SETTINGS, SETTINGS_LIMIT, Settings},
};
use crate::{
    answer::{EarlierFolder, EarlierPerson, NewFolder, PeopleBack, PeopleInCopy},
    failure::Failure,
    restic::{Repository, StoredCopy},
    thing::CopyId,
};

/// Where each server has the record. The end of it finds the record in a copy.
const RECORD: &str = "/anima-sharing/people.json";
/// The program that shares folders writes no larger record.
const LIMIT: usize = 4 << 20;
const NAME: &str = "People of the shared folders";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeopleAsk {
    pub copy: CopyId,
    pub job: Option<Uuid>,
}

/// The answer of the program that shares folders.
#[derive(Deserialize)]
struct Preview {
    people: Vec<PreviewPerson>,
    present: usize,
}

#[derive(Deserialize)]
struct PreviewPerson {
    name: String,
    folders: Vec<PreviewFolder>,
}

#[derive(Deserialize)]
struct PreviewFolder {
    from: Uuid,
    right: String,
    to: Option<Uuid>,
}

const UNREAD: Failure = Failure::internal("The program that shares folders could not be asked.");

impl Backup<'_> {
    /// Whether the copy of the settings takes the record of the people with it. A record that
    /// cannot be looked at counts, so that the copy then says that it is not complete.
    pub(super) fn has_people(&self) -> bool {
        let found = fs::symlink_metadata(&self.paths.people);
        !found.is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
    }

    /// Says who is in a copy and which folders they would open on this server. It changes nothing.
    ///
    /// # Errors
    /// The copy holds no people, or its record is damaged or from a newer version.
    pub fn people(&self, copy: &CopyId) -> Result<PeopleInCopy, Failure> {
        let found = self.find(copy)?;
        let request = self.request("preview-people", &found)?;
        let answer = self.people.ask(&request)?;
        let preview: Preview = serde_json::from_value(answer).map_err(|_| UNREAD)?;
        let settings = settings_in(&found, &found.opened.repository(self.engine));
        let here = self.shared.list()?;
        let folder = |folder: PreviewFolder| {
            let old = settings.as_ref().map(|settings| settings.folders.iter());
            let old = old.and_then(|mut all| all.find(|old| old.id == folder.from));
            let new = folder
                .to
                .and_then(|id| here.iter().find(|new| new.id == id));
            EarlierFolder {
                id: folder.from,
                name: old.map(|old| old.name.clone()),
                right: folder.right,
                folder: new.map(|new| NewFolder {
                    id: new.id,
                    name: new.name.clone(),
                }),
            }
        };
        let person = |person: PreviewPerson| EarlierPerson {
            name: person.name,
            folders: person.folders.into_iter().map(folder).collect(),
        };
        Ok(PeopleInCopy {
            copy: copy.clone(),
            people: preview.people.into_iter().map(person).collect(),
            present: preview.present,
        })
    }

    /// Brings all people of a copy to this server, which has none yet. They open the folders that
    /// were restored here from the same earlier folders, and no others.
    ///
    /// # Errors
    /// Nobody was added.
    pub fn restore_people(&self, ask: &PeopleAsk) -> Result<Answered<PeopleBack>, Failure> {
        let (_lock, running) =
            match self.enter(("backup-restore", NAME), ask.job, StartedBy::Person)? {
                Entered::New(lock, running) => (lock, running),
                Entered::Same(same) => return Ok(Answered::Same(same)),
            };
        let job = running.id();
        let state = self.find(&ask.copy).and_then(|found| {
            let bring = || {
                let mut request = self.request("restore-people", &found)?;
                request["requestId"] = json!(job);
                let answer = self.people.ask(&request)?;
                answer["state"].as_str().map(str::to_owned).ok_or(UNREAD)
            };
            bring().map_err(|failure| self.or_away(&found.opened, failure))
        });
        running.end(
            state.as_ref().err().map(|failure| failure.reason),
            self.now(),
        )?;
        Ok(Answered::Done(PeopleBack {
            job,
            copy: ask.copy.clone(),
            state: state?,
        }))
    }

    fn request(&self, action: &str, found: &Found<'_>) -> Result<Value, Failure> {
        const DAMAGED: Failure = Failure::refused("The people in this copy are damaged.");
        let path = people_of(&found.stored).ok_or(Failure::refused(
            "This copy holds no people of shared folders.",
        ))?;
        let bytes = read_people(&found.opened.repository(self.engine), &found.stored, &path)?;
        let record = String::from_utf8(bytes).map_err(|_| DAMAGED)?;
        let folders = self.origins()?.into_iter();
        let folders: Vec<_> = folders
            .map(|origin| json!({"from": origin.from, "to": origin.to}))
            .collect();
        Ok(json!({"action": action, "record": record, "folders": folders}))
    }
}

/// The path of the record in a copy of the settings.
pub(super) fn people_of(copy: &StoredCopy) -> Option<String> {
    let settings = thing_of(copy).is_some_and(|thing| thing.to_string() == "server");
    let mut paths = copy.paths.iter().filter(|_| settings);
    paths.find(|path| path.ends_with(RECORD)).cloned()
}

/// Only in the memory. restic compares what it reads with its sums.
pub(super) fn read_people(
    repository: &Repository<'_>,
    copy: &StoredCopy,
    path: &str,
) -> Result<Vec<u8>, Failure> {
    repository.read((&copy.copy, path), LIMIT)
}

fn settings_in(found: &Found<'_>, repository: &Repository<'_>) -> Option<Settings> {
    let path = format!("{}/{SETTINGS}", top_of(&found.stored)?);
    let bytes = repository.read((&found.stored.copy, &path), SETTINGS_LIMIT);
    serde_json::from_slice(&bytes.ok()?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A drive can come from a server that someone else controls.
    #[test]
    fn only_a_copy_of_the_settings_holds_people() {
        let copy = |tag: &str| StoredCopy {
            copy: "ab".repeat(32).parse().unwrap(),
            at: chrono::DateTime::UNIX_EPOCH.into(),
            tags: vec![tag.into()],
            paths: vec!["/run/files".into(), RECORD.into()],
            files: None,
            bytes: None,
        };
        assert_eq!(people_of(&copy("server")).as_deref(), Some(RECORD));
        for other in [&format!("folder:{}", Uuid::now_v7()), "app:photos", "other"] {
            assert_eq!(people_of(&copy(other)), None);
        }
    }
}
