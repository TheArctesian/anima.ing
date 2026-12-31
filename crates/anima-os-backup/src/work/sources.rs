//! What this server holds: what a copy takes, and what no copy holds yet.
use std::{fs, path::PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::{Backup, SharedFolder, first_line};
use crate::{
    answer::{NotCovered, Plan, PlannedPart, PlannedThing, Uncovered, WhyNot},
    durable,
    failure::Failure,
    manifest::LeftOut,
    thing::Thing,
};

pub(super) struct Source {
    pub thing: Thing,
    pub name: String,
    /// Absent for the settings of the server.
    pub folder: Option<SharedFolder>,
}

/// The settings that a copy of the server holds. Each member is named here, so a password, a key
/// or a token of the server cannot get in with a file that someone adds later.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Settings {
    pub version: u32,
    pub name: String,
    pub time_zone: Option<String>,
    pub folders: Vec<FolderSettings>,
    pub places: Vec<PlaceSettings>,
    /// The time of the nightly copy.
    pub at: String,
    pub apps: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct FolderSettings {
    pub id: Uuid,
    pub name: String,
    pub limit_bytes: u64,
    pub access: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct PlaceSettings {
    pub name: String,
    pub file_system: String,
}

pub(super) const SETTINGS: &str = "settings.json";
/// No settings of a server are larger.
pub(super) const SETTINGS_LIMIT: usize = 1024 * 1024;
pub(super) const PEOPLE: &str = "people of the shared folders, with their passwords";
const SERVER: &str = "Server settings";

impl Backup<'_> {
    /// Says what a copy would hold, stop and leave out.
    ///
    /// # Errors
    /// The shared folders cannot be read, or the thing does not exist.
    pub fn plan(&self, thing: Option<&Thing>) -> Result<Plan, Failure> {
        let folders = self.shared.list()?;
        let mut things = Vec::new();
        for source in sources(&folders)? {
            if thing.is_none_or(|wanted| *wanted == source.thing) {
                things.push(planned(source, self.has_people()));
            }
        }
        if things.is_empty() {
            return Err(UNKNOWN);
        }
        Ok(Plan {
            things,
            not_covered: not_covered(&folders, self.host.apps()),
        })
    }

    pub(super) fn source_of(&self, thing: &Thing) -> Result<Source, Failure> {
        sources(&self.shared.list()?)?
            .into_iter()
            .find(|source| source.thing == *thing)
            .ok_or(UNKNOWN)
    }

    /// Writes the settings of this server into `folder`.
    pub(super) fn write_settings(&self, folder: &PathBuf) -> Result<(), Failure> {
        let config = self.config()?;
        let active = self.shared.list()?.into_iter();
        let settings = Settings {
            version: 1,
            name: self.server_name(),
            time_zone: first_line(&self.paths.time_zone),
            folders: active
                .filter(|folder| folder.removed.is_none())
                .map(|folder| FolderSettings {
                    id: folder.id,
                    name: folder.name,
                    limit_bytes: folder.limit_bytes,
                    access: folder.access,
                })
                .collect(),
            places: config
                .places
                .into_iter()
                .map(|place| PlaceSettings {
                    name: place.name,
                    file_system: place.file_system,
                })
                .collect(),
            at: config.at.format("%H:%M").to_string(),
            apps: self.host.apps(),
        };
        // An older run can have left the folder.
        let _ = fs::remove_dir_all(folder);
        durable::folder(folder)?;
        durable::write(&folder.join(SETTINGS), &settings)
    }
}

const UNKNOWN: Failure = Failure::refused("This server does not hold this thing.");

/// The settings of the server first: they are small and tell what the rest is.
pub(super) fn sources(folders: &[SharedFolder]) -> Result<Vec<Source>, Failure> {
    let mut all = vec![Source {
        thing: "server".parse()?,
        name: SERVER.into(),
        folder: None,
    }];
    for folder in folders.iter().filter(|folder| folder.removed.is_none()) {
        all.push(Source {
            thing: format!("folder:{}", folder.id).parse()?,
            name: folder.name.clone(),
            folder: Some(folder.clone()),
        });
    }
    Ok(all)
}

pub(super) fn not_covered(folders: &[SharedFolder], apps: Option<Vec<String>>) -> Vec<NotCovered> {
    let yet = |kind, names| NotCovered {
        kind,
        why: WhyNot::NotBackedUpYet,
        names,
    };
    let mut all = Vec::new();
    if apps.as_ref().is_none_or(|names| !names.is_empty()) {
        all.push(yet(Uncovered::Apps, apps));
    }
    all.push(yet(Uncovered::Workspaces, None));
    let removed = folders.iter().filter(|folder| folder.removed.is_some());
    let removed: Vec<_> = removed.map(|folder| folder.name.clone()).collect();
    if !removed.is_empty() {
        all.push(NotCovered {
            kind: Uncovered::Folders,
            why: WhyNot::InRemoved,
            names: Some(removed),
        });
    }
    all
}

pub(super) fn left_out(thing: &Thing) -> Vec<LeftOut> {
    if thing.folder().is_some() {
        return Vec::new();
    }
    vec![LeftOut {
        name: "passwords and keys of the server".into(),
        why: "A new server makes its own.".into(),
        intended: true,
    }]
}

fn planned(source: Source, has_people: bool) -> PlannedThing {
    let with_people = has_people && source.folder.is_none();
    let part = match &source.folder {
        Some(folder) => PlannedPart {
            name: "files".into(),
            bytes: folder.used_bytes,
        },
        None => PlannedPart {
            name: "settings".into(),
            bytes: None,
        },
    };
    let people = with_people.then(|| PlannedPart {
        name: PEOPLE.into(),
        bytes: None,
    });
    PlannedThing {
        left_out: left_out(&source.thing),
        thing: source.thing,
        name: source.name,
        parts: [part].into_iter().chain(people).collect(),
        stops: Vec::new(),
    }
}
