use std::{collections::BTreeSet, net::SocketAddr};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Setting;
use crate::{
    Error, Result,
    engine::{
        Amount,
        survey::{LeftOut, Tally},
    },
    path::{Pick, SourcePath},
    private,
    request::Password,
};

const VERSION: u8 = 1;
/// The room that the drive needs for each file beside its bytes.
const FILE_ROOM: u64 = 4096;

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
    /// The drive was not closed well, so its newest files can be missing.
    pub unclean: bool,
    /// The parts to leave out that are not at the source.
    pub missing: Vec<SourcePath>,
    /// Covers each path, size and reason, so that equal numbers of other files are not the same.
    pub seal: String,
}

impl Check {
    pub fn new(tally: Tally, unclean: bool, missing: BTreeSet<SourcePath>) -> Self {
        Self {
            files: tally.found.files,
            bytes: tally.found.bytes,
            free_bytes: None,
            fits: None,
            seal: tally.seal(),
            left: tally.left,
            left_count: tally.left_count,
            unclean,
            missing: missing.into_iter().collect(),
        }
    }

    /// Whether a person who agreed to this check agreed to what `now` found.
    pub fn agrees(&self, now: &Self) -> bool {
        (self.files, self.bytes, self.left_count) == (now.files, now.bytes, now.left_count)
            && self.seal == now.seal
            && self.unclean == now.unclean
            && self.missing == now.missing
    }

    /// Compare with the free space. What is in the private folder already needs no more.
    pub fn compare(&mut self, free: Option<u64>, kept: Amount) {
        let files = self.files.saturating_sub(kept.files);
        let bytes = self.bytes.saturating_sub(kept.bytes);
        let room = files.saturating_mul(FILE_ROOM).saturating_add(bytes);
        self.free_bytes = free;
        self.fits = free.map(|free| room <= free);
    }
}

/// The numbers of the check that a person approved, when the source is not like that any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Changed {
    pub files: u64,
    pub bytes: u64,
    pub left_count: u64,
}

impl Changed {
    /// The approved check counts only what had no name in the shared folder at that time, so
    /// `placed` comes on top.
    pub const fn new(check: &Check, placed: Amount) -> Self {
        Self {
            files: check.files + placed.files,
            bytes: check.bytes + placed.bytes,
            left_count: check.left_count,
        }
    }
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
    /// The check is another one than the person approved.
    pub changed: Option<Changed>,
    /// What has its name in the shared folder already, while the rest waits for the person.
    pub placed: BTreeSet<SourcePath>,
    pub placed_amount: Amount,
    /// What the private folder holds, for the space that the rest needs.
    pub kept: Amount,
    /// How far the approved check is, and at rest or at the end all that is in the shared folder.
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
            changed: None,
            placed: BTreeSet::new(),
            placed_amount: Amount::default(),
            kept: Amount::default(),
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
        all.filter(|(_, pick)| {
            !self.taken.contains(&pick.path) && !self.placed.contains(&pick.path)
        })
    }

    /// Nothing worked on the job yet.
    pub fn is_new(&self) -> bool {
        self.phase == Phase::Checking && self.check.is_none() && self.error.is_none()
    }

    /// Whether the files have no names in the shared folder yet, and none gets one now.
    pub fn can_cancel(&self) -> bool {
        !matches!(self.phase, Phase::Placing | Phase::Ending(Outcome::Done))
    }

    pub fn is_whole(&self) -> bool {
        self.picks.iter().any(|pick| pick.path.is_whole())
    }

    /// The names inside `pick` that do not come for a reason of this server, and the parts that
    /// the person left out. A part inside such a name is not met.
    pub fn passed_by<'a>(&self, pick: &'a Pick) -> (Vec<SourcePath>, Vec<&'a SourcePath>) {
        let here = self.taken.iter().chain(&self.placed);
        let passed: Vec<_> = here
            .filter(|name| name.is_below(&pick.path))
            .cloned()
            .collect();
        let hidden = |part: &SourcePath| {
            let inside = |name: &SourcePath| part == name || part.is_below(name);
            passed.iter().any(inside)
        };
        let parts = pick.skip.iter().filter(|part| !hidden(part)).collect();
        (passed, parts)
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
