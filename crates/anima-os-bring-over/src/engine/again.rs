//! What to do with a file or a folder that cannot be read: find out whether the source is still
//! there, and do not wear out a drive that fails.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, Read as _},
    os::fd::{BorrowedFd, OwnedFd},
};

use rustix::io::Errno;
use serde::{Deserialize, Serialize};

use super::{names::Names, walk::Left};
use crate::{Error, Result};

/// How often the source may go away at the same file before that file is left behind.
const GONE: u32 = 5;
/// Files in a row that only a new connection could read: the old connection is of no use.
const RESCUED: u32 = 3;
/// A file that had another size so often after it was copied, such as a log, stays at the source.
const CHANGES: u32 = 2;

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

/// More files than this are not remembered between two runs.
const REMEMBERED: usize = 10_000;

/// The files and folders that made trouble. A run hands them to the next one, so that a drive that
/// fails is not read again after each approval.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trouble {
    bad: BTreeSet<String>,
    /// How often a file had another size after it was copied.
    changed: BTreeMap<String, u32>,
    #[serde(skip)]
    gone: BTreeMap<String, u32>,
}

impl Trouble {
    /// What the next run must know.
    #[must_use]
    pub fn remembered(&self) -> Self {
        let changed = self.changed.iter().take(REMEMBERED);
        Self {
            bad: self.bad.iter().take(REMEMBERED).cloned().collect(),
            changed: changed
                .map(|(path, times)| (path.clone(), *times))
                .collect(),
            gone: BTreeMap::new(),
        }
    }
}

/// What a source that answers gives for a path.
#[derive(Debug)]
pub enum Opened {
    Open(OwnedFd),
    /// It does not give this name now. Later it can.
    Refused,
    /// The drive cannot read it.
    Bad,
}

/// Connect to the source again and open this path.
pub type Connect<'a> = dyn FnMut(&str) -> Result<Opened> + 'a;

/// The error is about the way to the source, and not about one file.
const fn is_connection(errno: Errno) -> bool {
    matches!(
        errno,
        Errno::HOSTDOWN
            | Errno::HOSTUNREACH
            | Errno::NETDOWN
            | Errno::NETUNREACH
            | Errno::NOTCONN
            | Errno::CONNRESET
            | Errno::CONNABORTED
            | Errno::CONNREFUSED
            | Errno::TIMEDOUT
            | Errno::PIPE
            | Errno::SHUTDOWN
            | Errno::AGAIN
            | Errno::NODEV
            | Errno::NXIO
            | Errno::NOMEDIUM
            | Errno::STALE
    )
}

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

    /// Why this file stays at the source, when an earlier look or an earlier run showed it.
    pub(super) fn known(&self, path: &str) -> Option<Left> {
        let changes = self.trouble.changed.get(path).copied().unwrap_or(0);
        if self.is_bad(path) {
            Some(Left::Unreadable)
        } else {
            (changes >= CHANGES).then_some(Left::Changing)
        }
    }

    /// The file has another size than its copy from an earlier pass.
    pub(super) fn changed(&mut self, path: &str) {
        *self.trouble.changed.entry(path.to_owned()).or_default() += 1;
    }

    fn give_up(&mut self, path: &str) {
        self.trouble.bad.insert(path.to_owned());
    }

    /// The source went away at this path. When that comes again and again, the path is the reason.
    fn gone(&mut self, path: &str) {
        let times = self.trouble.gone.entry(path.to_owned()).or_default();
        *times += 1;
        if *times == GONE {
            self.give_up(path);
        }
    }

    /// The path could not be read through a new connection either.
    pub(super) fn failed(&mut self, path: &str, errno: Errno) -> Result<()> {
        if is_connection(errno) {
            self.gone(path);
            return Err(Error::SourceGone);
        }
        self.give_up(path);
        Ok(())
    }

    /// Open a path that could not be read through a new connection. `None`: the source answers, and
    /// does not give it.
    pub(super) fn reopen(&mut self, path: &str) -> Result<Option<OwnedFd>> {
        match (self.connect)(path) {
            Ok(Opened::Open(open)) => Ok(Some(open)),
            Ok(Opened::Refused) => Ok(None),
            Ok(Opened::Bad) => {
                self.give_up(path);
                Ok(None)
            }
            Err(error) => {
                self.gone(path);
                Err(error)
            }
        }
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
