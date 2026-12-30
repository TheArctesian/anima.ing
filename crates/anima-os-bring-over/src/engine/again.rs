//! What to do with a file or a folder that cannot be read: find out whether the source is still
//! there, and do not wear out a drive that fails.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, Read as _},
    os::fd::{BorrowedFd, OwnedFd},
};

use super::names::Names;
use crate::{Error, Result};

/// How often the source may go away at the same file before that file is left behind.
const GONE: u32 = 5;
/// Files in a row that only a new connection could read: the old connection is of no use.
const RESCUED: u32 = 3;

/// The two ways to get bytes from a source.
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub file: fn(&mut File, &mut [u8]) -> io::Result<usize>,
    pub folder: fn(BorrowedFd<'_>) -> rustix::io::Result<Names>,
}

impl Reading {
    pub const SYSTEM: Self = Self {
        file: |file, buffer| file.read(buffer),
        folder: |open| Names::of(open),
    };
}

/// More bad files than this are not remembered between two runs.
const REMEMBERED: usize = 10_000;

/// The files and folders that made trouble. A run hands them to the next one, so that a drive that
/// fails is not read again after each approval.
#[derive(Debug, Default)]
pub struct Trouble {
    bad: BTreeSet<String>,
    gone: BTreeMap<String, u32>,
}

impl Trouble {
    #[must_use]
    pub fn new(bad: BTreeSet<String>) -> Self {
        Self {
            bad,
            gone: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn bad(&self) -> Vec<&String> {
        self.bad.iter().take(REMEMBERED).collect()
    }
}

/// Connect to the source again and open this path. `None`: the source answers, and the path cannot
/// be opened.
pub type Connect<'a> = dyn FnMut(&str) -> Result<Option<OwnedFd>> + 'a;

pub struct Again<'a> {
    connect: &'a mut Connect<'a>,
    trouble: &'a mut Trouble,
    pub(super) reading: Reading,
    rescued: u32,
}

impl<'a> Again<'a> {
    pub fn new(connect: &'a mut Connect<'a>, trouble: &'a mut Trouble, reading: Reading) -> Self {
        Self {
            connect,
            trouble,
            reading,
            rescued: 0,
        }
    }

    /// It is known to be bad, so it is not read any more.
    pub(super) fn is_bad(&self, path: &str) -> bool {
        self.trouble.bad.contains(path)
    }

    pub(super) fn give_up(&mut self, path: &str) {
        self.trouble.bad.insert(path.to_owned());
    }

    /// Open a path that could not be read through a new connection.
    pub(super) fn reopen(&mut self, path: &str) -> Result<Option<OwnedFd>> {
        let opened = (self.connect)(path);
        match &opened {
            Ok(Some(_)) => {}
            Ok(None) => self.give_up(path),
            Err(_) => {
                let times = self.trouble.gone.entry(path.to_owned()).or_default();
                *times += 1;
                if *times == GONE {
                    self.give_up(path);
                }
            }
        }
        opened
    }

    pub(super) const fn worked(&mut self) {
        self.rescued = 0;
    }

    /// The new connection could read what the old one could not.
    pub(super) const fn rescued(&mut self) -> Result<()> {
        self.rescued += 1;
        if self.rescued == RESCUED {
            return Err(Error::SourceGone);
        }
        Ok(())
    }
}
