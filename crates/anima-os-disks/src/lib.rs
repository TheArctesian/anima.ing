//! Identity, health and erase safety of drives, shared by the installer and by the drive work of
//! an installed system. Nothing here erases a drive that the caller has not already confirmed.
#![cfg(target_os = "linux")]

pub mod command;
pub mod condition;
pub mod disks;
pub mod health;
pub mod hold;
pub mod release;
pub mod smart;
pub mod unfinished;
pub mod wipe;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Refused(&'static str),
    #[error("Could not access local storage. Stop and inspect the device before retrying.")]
    Io(#[from] std::io::Error),
    #[error("The disk inventory is invalid.")]
    Json(#[from] serde_json::Error),
    #[error("The storage command {0} failed. Check the local system journal.")]
    Command(&'static str),
    #[error("The storage command {0} timed out. Check the disk before retrying.")]
    CommandTimeout(&'static str),
}

pub type Result<T> = std::result::Result<T, Error>;
