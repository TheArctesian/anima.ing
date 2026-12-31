//! Which folder of this server came from which folder of an earlier one. Only a restore of a whole
//! folder is noted, because a name or a single file says nothing about who may open the folder.
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Backup;
use crate::{
    durable::{self, Version},
    failure::Failure,
    thing::Thing,
};

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Origins {
    version: Version,
    /// The newest first.
    folders: Vec<Origin>,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Origin {
    pub from: Uuid,
    pub to: Uuid,
}

impl Backup<'_> {
    /// Notes that the new folder `to` holds all files of a copy of `thing`.
    pub(super) fn note_origin(&self, thing: &Thing, to: Uuid) -> Result<(), Failure> {
        let Some(from) = thing.folder().and_then(|id| id.parse().ok()) else {
            return Ok(());
        };
        let here = self.shared.list()?;
        // A damaged list only means that fewer people open fewer folders.
        let mut all: Origins = durable::read(&self.paths.origins()).unwrap_or_default();
        all.folders
            .retain(|known| here.iter().any(|folder| folder.id == known.to));
        all.folders.insert(0, Origin { from, to });
        durable::write(&self.paths.origins(), &all)
    }

    /// The newest folder that came from each earlier one. A folder in Removed does not count.
    pub(super) fn origins(&self) -> Result<Vec<Origin>, Failure> {
        let here = self.shared.list()?;
        let all: Origins = durable::read(&self.paths.origins())?;
        let mut newest: Vec<Origin> = Vec::new();
        for origin in all.folders {
            let there = here
                .iter()
                .any(|folder| folder.id == origin.to && folder.removed.is_none());
            if there && newest.iter().all(|known| known.from != origin.from) {
                newest.push(origin);
            }
        }
        Ok(newest)
    }
}
