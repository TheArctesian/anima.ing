//! What a walk found, and the look before a copy, which writes nothing.
use std::ffi::CStr;

use rustix::fs::Stat;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use super::{
    Amount, Pulse,
    again::Again,
    walk::{Found, Left, Visit},
};
use crate::{Error, Result};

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

pub struct Survey<'a> {
    pub tally: Tally,
    pub pulse: &'a mut Pulse<'a>,
}

impl Visit for Survey<'_> {
    fn enter(&mut self, _: &str, _: &CStr) -> Result<()> {
        (self.pulse)(self.tally.found)
    }

    fn leave(&mut self, _: &Stat) -> Result<()> {
        Ok(())
    }

    fn file(&mut self, found: Found<'_>, again: &mut Again<'_>) -> Result<()> {
        if again.is_bad(found.path) {
            return self.left(found.path, Left::Unreadable);
        }
        let size = u64::try_from(found.stat.st_size).unwrap_or(0);
        self.tally.file(found.path, size)?;
        (self.pulse)(self.tally.found)
    }

    fn left(&mut self, path: &str, why: Left) -> Result<()> {
        self.tally.left(path, why);
        (self.pulse)(self.tally.found)
    }
}
