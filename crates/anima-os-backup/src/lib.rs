//! Encrypted copies through restic.
//!
//! An evaluation: nothing ships it. It holds the boundary to restic, the schedule and the state.
//! Secrets reach restic only through a private file or its own environment. No error of this crate
//! carries text of restic, because that text can hold private file names.
#![cfg(unix)]

mod drive;
mod durable;
mod failure;
mod manifest;
mod place;
mod process;
mod report;
mod restic;
mod schedule;
mod state;
mod thing;

pub use drive::{Drive, DriveId, Mounts};
pub use failure::{Failure, Reason};
pub use manifest::{LeftOut, Manifest, Part};
pub use place::{Location, Login, Place, Secret};
pub use report::{Copied, Entry, Page, Progress, Restored, StoredCopy};
pub use restic::{CopySource, Engine, Repository};
pub use schedule::{Clock, Due, Schedule, Wait};
pub use state::{History, State};
pub use thing::{CopyId, Thing};
