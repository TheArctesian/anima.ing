//! Encrypted copies through restic.
//!
//! `work` holds the commands, `restic` the boundary to that program, `answer` the JSON of each command.
//! Secrets reach restic only through a private file or its own environment. No error of this crate
//! carries text of restic, because that text can hold private file names.
#![cfg(unix)]

pub mod answer;
pub mod command;
mod durable;
mod failure;
mod manifest;
mod place;
mod restic;
mod schedule;
mod state;
mod thing;
pub mod work;

pub use failure::{Failure, Reason};
pub use manifest::{LeftOut, Manifest, Part};
pub use place::{Drive, DriveId, Location, Login, Mounts, Place, Secret};
pub use restic::{
    Copied, CopySource, Engine, Entry, Key, KeyOf, Mark, Measured, Page, Progress, Repository,
    Restored, StoredCopy,
};
pub use schedule::{Clock, Due, Schedule, Wait};
pub use state::{History, State};
pub use thing::{CopyId, Thing};
