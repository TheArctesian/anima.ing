use std::{collections::BTreeSet, net::SocketAddr};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Setting;
use crate::{
    Error, Result,
    engine::{Amount, survey::LeftOut},
    path::{Pick, SourcePath},
    private,
    request::Password,
};

const VERSION: u8 = 1;

/// Where the files come from, without the password.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Origin {
    Drive {
        id: String,
        name: String,
    },
    Server {
        /// The one address for the whole copy, also after a restart.
        address: SocketAddr,
        typed: String,
        user: Option<String>,
    },
}

impl Origin {
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Drive { .. } => "drive",
            Self::Server { .. } => "server",
        }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::Drive { name, .. } => name,
            Self::Server { typed, .. } => typed,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "step", content = "outcome")]
pub(crate) enum Phase {
    Checking,
    Ready,
    Copying,
    /// Each file is safe in the private folder. The source is not needed any more.
    Placing,
    /// The outcome is certain. What is left is to clean up and to tell the journal.
    Ending(Outcome),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Outcome {
    Done,
    Failed,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Check {
    pub files: u64,
    pub bytes: u64,
    pub free_bytes: Option<u64>,
    pub fits: Option<bool>,
    pub left: Vec<LeftOut>,
    pub left_count: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Problem {
    pub code: String,
    pub message: String,
}

impl From<Error> for Problem {
    fn from(error: Error) -> Self {
        Self {
            code: error.code().into(),
            message: error.to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Record {
    version: u8,
    pub id: Uuid,
    pub from: Origin,
    /// A lost password must not turn into an anonymous sign-in.
    pub has_password: bool,
    pub picks: Vec<Pick>,
    /// The picks whose name the shared folder has already. For a whole drive, the names at its top.
    pub taken: BTreeSet<SourcePath>,
    pub folder: Uuid,
    pub phase: Phase,
    /// The unit should work on the job now, also after a restart.
    pub wanted: bool,
    pub check: Option<Check>,
    pub done: Option<Amount>,
    pub error: Option<Problem>,
    /// The inode of the private folder in the shared folder, while it exists.
    pub staging: Option<u64>,
    pub created_at: u64,
    pub ended_at: Option<u64>,
    pub dismissed: bool,
}

impl Record {
    pub fn new(id: Uuid, from: Origin, picks: Vec<Pick>, folder: Uuid) -> Self {
        Self {
            version: VERSION,
            id,
            from,
            has_password: false,
            picks,
            taken: BTreeSet::new(),
            folder,
            phase: Phase::Checking,
            wanted: true,
            check: None,
            done: None,
            error: None,
            staging: None,
            created_at: super::now(),
            ended_at: None,
            dismissed: false,
        }
    }

    /// The picks that are copied, with their numbers.
    pub fn chosen(&self) -> impl Iterator<Item = (usize, &Pick)> {
        let all = self.picks.iter().enumerate();
        all.filter(|(_, pick)| !self.taken.contains(&pick.path))
    }

    /// What the walk through `pick` passes by. A part inside a taken name is not met there.
    pub fn passed_by(&self, pick: &Pick) -> Vec<SourcePath> {
        let hidden = |part: &SourcePath| self.taken.iter().any(|name| part.is_below(name));
        let skips = pick.skip.iter().filter(|part| !hidden(part));
        let taken = self.taken.iter().filter(|name| name.is_below(&pick.path));
        skips.chain(taken).cloned().collect()
    }

    pub fn save(&self, setting: &Setting<'_>) -> Result<()> {
        private::write(&setting.record(self.id), self)
    }

    pub fn find(setting: &Setting<'_>, id: Uuid) -> Result<Option<Self>> {
        let found: Option<Self> = private::read(&setting.record(id))?;
        if found
            .as_ref()
            .is_some_and(|record| record.version != VERSION || record.id != id)
        {
            return Err(Error::Failed("The record of the copy cannot be read."));
        }
        Ok(found)
    }

    pub fn load(setting: &Setting<'_>, id: Uuid) -> Result<Self> {
        Self::find(setting, id)?.ok_or(Error::NotFound("There is no such copy."))
    }

    /// Every record that can be read, and the jobs whose record cannot.
    pub fn all(setting: &Setting<'_>) -> Result<(Vec<Self>, Vec<Uuid>)> {
        let (mut records, mut damaged) = (Vec::new(), Vec::new());
        for entry in std::fs::read_dir(&setting.state).map_err(Error::at_records)? {
            let name = entry.map_err(Error::at_records)?.file_name();
            let id = name.to_str().and_then(|name| name.strip_suffix(".json"));
            let Some(id) = id.and_then(|id| Uuid::parse_str(id).ok()) else {
                continue;
            };
            match Self::find(setting, id) {
                Ok(found) => records.extend(found),
                Err(_) => damaged.push(id),
            }
        }
        records.sort_by_key(|record| (std::cmp::Reverse(record.created_at), record.id));
        Ok((records, damaged))
    }

    pub fn password(&self, setting: &Setting<'_>) -> Result<Option<Password>> {
        if !self.has_password {
            return Ok(None);
        }
        let bytes = std::fs::read(setting.secret(self.id)).map_err(Error::at_records)?;
        String::from_utf8(bytes)
            .map(|text| Some(Password::new(text)))
            .map_err(|_| Error::Failed("The record of the copy cannot be read."))
    }
}
