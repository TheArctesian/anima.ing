//! What a walk found, and the look before a copy, which writes nothing.
use std::ffi::CStr;

use rustix::fs::Stat;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use super::{
    Amount, Finished, Pulse,
    again::Again,
    staging::Staging,
    walk::{Found, Left, Visit},
};
use crate::{Error, Result, path::SourcePath};

const SHOWN: usize = 100;
const FILES: u64 = 5_000_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeftOut {
    pub path: String,
    pub code: Left,
}

/// What a walk found and what stays at the source. Two walks that found the same are equal in each
/// number and in the seal, in whatever order the source gave the names.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub found: Amount,
    /// The first names that stay at the source.
    pub left: Vec<LeftOut>,
    pub left_count: u64,
    seal: u128,
}

impl Tally {
    /// # Errors
    /// `TooMany`: these are more files than one job can bring.
    pub fn file(&mut self, path: &str, size: u64) -> Result<()> {
        self.found.add(size);
        self.mark(path, &format!("file {size}"));
        if self.found.files > FILES {
            return Err(Error::TooMany(
                "One copy brings at most 5 million files. Choose fewer folders.",
            ));
        }
        Ok(())
    }

    pub fn left(&mut self, path: &str, code: Left) {
        self.left_count += 1;
        self.mark(path, &format!("{code:?}"));
        if self.left.len() < SHOWN {
            let path = path.to_owned();
            self.left.push(LeftOut { path, code });
        }
    }

    /// One text for all paths, sizes and reasons.
    #[must_use]
    pub fn seal(&self) -> String {
        format!("{:032x}", self.seal)
    }

    /// A sum does not depend on the order.
    fn mark(&mut self, path: &str, what: &str) {
        let hash = Sha256::new()
            .chain_update(path)
            .chain_update([0])
            .chain_update(what)
            .finalize();
        let half = hash
            .first_chunk()
            .map_or(0, |half| u128::from_be_bytes(*half));
        self.seal = self.seal.wrapping_add(half);
    }
}

/// What an earlier pass copied of the folder with the number `index`, whose path is `top`.
#[derive(Clone, Copy)]
pub struct Copied<'a> {
    pub staging: &'a Staging,
    pub finished: &'a Finished,
    pub index: usize,
    pub top: &'a SourcePath,
}

impl Copied<'_> {
    /// Whether the copy of this file needs no more room. When the time proves nothing, the copy
    /// reads the file again, and writes it only when it has other bytes.
    fn has(&self, found: &Found<'_>) -> bool {
        let inside = found.path.strip_prefix(self.top.as_str());
        let inside = inside.unwrap_or(found.path).trim_start_matches('/');
        let path = format!("{}/{inside}", self.index);
        let known = self.finished.has(found.path, &found.stat);
        (known || !self.finished.proves(&found.stat)) && self.staging.has_copy(&path, &found.stat)
    }
}

pub struct Survey<'a> {
    pub tally: Tally,
    /// The files of the tally that are copied already.
    pub kept: Amount,
    pub copied: Option<Copied<'a>>,
    pub pulse: &'a mut Pulse<'a>,
}

impl<'a> Survey<'a> {
    #[must_use]
    pub const fn new(tally: Tally, pulse: &'a mut Pulse<'a>) -> Self {
        Self {
            tally,
            kept: Amount { files: 0, bytes: 0 },
            copied: None,
            pulse,
        }
    }
}

impl Visit for Survey<'_> {
    fn enter(&mut self, _: &str, _: &CStr) -> Result<()> {
        (self.pulse)(self.tally.found)
    }

    fn leave(&mut self, _: &Stat) -> Result<()> {
        Ok(())
    }

    fn file(&mut self, found: Found<'_>, again: &mut Again<'_>) -> Result<()> {
        if let Some(why) = again.known(found.path) {
            return self.left(found.path, why);
        }
        let size = u64::try_from(found.stat.st_size).unwrap_or(0);
        if self.copied.is_some_and(|copied| copied.has(&found)) {
            self.kept.add(size);
        }
        self.tally.file(found.path, size)?;
        (self.pulse)(self.tally.found)
    }

    fn left(&mut self, path: &str, why: Left) -> Result<()> {
        self.tally.left(path, why);
        (self.pulse)(self.tally.found)
    }
}
