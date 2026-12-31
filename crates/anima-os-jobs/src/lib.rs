//! A record of long work: written by the program that does the work, read by the console.
//!
//! Each owner (for example `drives`) writes only its own two folders:
//! `<records>/<owner>/<id>.json`, which survives a restart, and `<volatile>/<owner>/`, which
//! holds the progress and the lock of each running worker. The lock, not the record, tells
//! running work from interrupted work.
#![cfg(unix)]

mod folder;
mod journal;
mod name;
mod reader;
mod record;
mod replace;
mod worker;

pub use journal::{Begun, Journal, Recovery, StartedBy};
pub use name::{Name, Subject};
pub use reader::{Job, Row, Source, Unreadable, read};
pub use record::{AfterRestart, Draft, Progress, Record, State, Unit};
pub use worker::{Unfinished, Worker};

use std::{io, path::PathBuf};

/// The two parent folders. They exist already, and only the system may write to them.
#[derive(Clone, Debug)]
pub struct Folders {
    /// Survives a restart, for example `/persist/anima-jobs`.
    pub records: PathBuf,
    /// Empty after a restart, for example `/run/anima-jobs`.
    pub volatile: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("A name has 1 to 48 lower-case letters, digits or hyphens and starts with a letter.")]
    Name,
    #[error("A subject has 1 to 120 characters and no control characters.")]
    Subject,
    #[error("The job is not in the journal.")]
    NotFound,
    #[error("This request already belongs to different work.")]
    Conflict,
    #[error("Too many jobs are open. Finish or dismiss some of them.")]
    Full,
    #[error("Another program is working on this now.")]
    Busy,
    #[error("The job cannot do this while it is {0}.")]
    NotAllowed(State),
    #[error("The record of the job cannot be read.")]
    Damaged,
    #[error("Could not access the job folder.")]
    Io(#[from] io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
