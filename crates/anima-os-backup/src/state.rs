//! What happened to the copies of each thing, kept over a restart. It holds no path, no address
//! and no key.
use std::{collections::BTreeMap, fs, io, path::Path};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    durable,
    failure::{Failure, Reason},
    report::Copied,
    thing::{CopyId, Thing},
};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct History {
    /// The time and identifier of the newest complete copy.
    pub copied: Option<DateTime<Utc>>,
    pub copy: Option<CopyId>,
    /// The last start of this turn, and the number of starts that may have stopped the
    /// application. A start that lost its power counts too.
    pub tried: Option<DateTime<Utc>>,
    pub tries: u32,
    /// The first try of this turn that found the place away.
    pub away_since: Option<DateTime<Utc>>,
    pub failure: Option<Reason>,
}

impl History {
    pub(crate) fn latest(&self) -> Option<DateTime<Utc>> {
        self.copied.max(self.away_since).max(self.tried)
    }

    /// Records the start of a try. Store it before the work, so that a crash cannot hide it.
    pub fn begin(&mut self, (turn, at): (DateTime<Utc>, DateTime<Utc>)) {
        let same_turn = self.tried.is_some_and(|tried| (turn..=at).contains(&tried));
        self.tries = if same_turn { self.tries } else { 0 }.saturating_add(1);
        self.tried = Some(at);
        self.failure = None;
    }

    /// Records the result of one try in the turn that began at `turn`. An incomplete copy never
    /// becomes the newest good one.
    pub fn record(
        &mut self,
        (turn, at): (DateTime<Utc>, DateTime<Utc>),
        result: &Result<Copied, Failure>,
    ) {
        let reason = match result {
            Ok(copied) if copied.complete => {
                *self = Self {
                    copied: Some(at),
                    copy: Some(copied.copy.clone()),
                    ..Self::default()
                };
                return;
            }
            Ok(_) => Reason::Incomplete,
            Err(failure) => failure.reason,
        };
        self.away_since = (reason == Reason::TargetAway).then(|| {
            let same_turn = self.away_since.filter(|since| (turn..=at).contains(since));
            same_turn.unwrap_or(at)
        });
        if reason == Reason::TargetAway {
            // The place is asked first, so nothing was stopped.
            self.tries = self.tries.saturating_sub(1);
        }
        self.failure = Some(reason);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    version: u32,
    pub things: BTreeMap<Thing, History>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            version: 1,
            things: BTreeMap::new(),
        }
    }
}

impl State {
    /// # Errors
    /// The file is damaged or newer than this program. It is never treated as empty: that would
    /// hide that copies failed.
    pub fn read(path: &Path) -> Result<Self, Failure> {
        const DAMAGED: Failure =
            Failure::new(Reason::NeedsPerson, "The backup record cannot be read.");
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(_) => return Err(DAMAGED),
        };
        serde_json::from_slice(&bytes)
            .ok()
            .filter(|state: &Self| state.version == 1)
            .ok_or(DAMAGED)
    }

    /// # Errors
    /// The file cannot be written. The old one is then unchanged.
    pub fn write(&self, path: &Path) -> Result<(), Failure> {
        serde_json::to_vec(self)
            .map_err(io::Error::from)
            .and_then(|bytes| durable::replace(path, &bytes))
            .map_err(|_| Failure::internal("The backup record could not be written."))
    }
}

#[cfg(test)]
mod tests;
