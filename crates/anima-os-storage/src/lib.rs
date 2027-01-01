#![cfg(target_os = "linux")]

mod btrfs;
mod clock;
mod command;
mod drives;
mod inventory;
mod mounts;
pub mod protection;
mod records;
mod saved;
mod usage;

pub use drives::{DriveReport, drives, save_drives, saved_drives, watch_drives};
pub use inventory::{VolumeObservation, inventory};
pub use mounts::mount_recorded;
pub use records::{MAX_VOLUMES, RECORD_NAME, Volume};
pub use usage::{Usage, save_usage, saved_usage, usage};

const PERSIST: &str = "/persist";
const VOLUME_MOUNTS: &str = "/persist/volumes";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Refused(&'static str),
    #[error("Could not access recorded data volumes. Check local storage.")]
    Io(#[from] std::io::Error),
    #[error("The recorded volume list or mount inventory is invalid.")]
    Json(#[from] serde_json::Error),
    #[error("The storage command {0} failed. Check local storage.")]
    Command(&'static str),
}

pub type Result<T> = std::result::Result<T, Error>;

impl From<anima_os_disks::Error> for Error {
    fn from(error: anima_os_disks::Error) -> Self {
        use anima_os_disks::Error as Disks;
        match error {
            Disks::Refused(why) => Self::Refused(why),
            Disks::Io(error) => Self::Io(error),
            Disks::Json(_) => Self::Refused("The disk inventory is invalid."),
            Disks::Command(program) | Disks::CommandTimeout(program) => Self::Command(program),
        }
    }
}

/// The system drive takes no more writes until a restart. Unknown counts as no.
fn read_only() -> bool {
    anima_os_maintenance::durable::refuses_writes(std::path::Path::new(PERSIST)).unwrap_or(false)
}

fn require_root(refusal: &'static str) -> Result<()> {
    if rustix::process::geteuid().is_root() {
        Ok(())
    } else {
        Err(Error::Refused(refusal))
    }
}
