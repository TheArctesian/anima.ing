//! The look before a copy: what would come, and what stays at the source. It writes nothing.
use std::ffi::CStr;

use rustix::fs::Stat;
use serde::{Deserialize, Serialize};

use super::{
    Amount, Pulse,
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

/// What stays at the source: the first names, and the count of all.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AllLeft {
    pub shown: Vec<LeftOut>,
    pub count: u64,
}

impl AllLeft {
    pub fn add(&mut self, path: &str, code: Left) {
        self.count += 1;
        if self.shown.len() < SHOWN {
            let path = path.to_owned();
            self.shown.push(LeftOut { path, code });
        }
    }
}

pub struct Survey<'a> {
    pub found: Amount,
    pub left: AllLeft,
    pub pulse: &'a mut Pulse<'a>,
}

impl Visit for Survey<'_> {
    fn enter(&mut self, _: &CStr) -> Result<()> {
        (self.pulse)(self.found)
    }

    fn leave(&mut self, _: &Stat) -> Result<()> {
        Ok(())
    }

    fn file(&mut self, found: Found<'_>) -> Result<()> {
        self.found
            .add(u64::try_from(found.stat.st_size).unwrap_or(0));
        if self.found.files > FILES {
            return Err(Error::TooMany(
                "One copy brings at most 5 million files. Choose fewer folders.",
            ));
        }
        (self.pulse)(self.found)
    }

    fn left(&mut self, path: &str, why: Left) -> Result<()> {
        self.left.add(path, why);
        (self.pulse)(self.found)
    }
}
