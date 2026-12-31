//! Shared folders: records, limits, access and restore points.
#![cfg(target_os = "linux")]

mod answer;
pub mod broker;
mod btrfs;
mod budget;
pub mod command;
mod folders;
pub mod known;
mod record;
mod request;
mod reserve;
mod retention;
pub mod socket;
mod volumes;

pub use request::Request;

/// The account that owns each file in a shared folder. Applications run as it.
pub const FILES_ID: u32 = 60600;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("There is no such folder or restore point.")]
    NotFound,
    #[error("There is no such file or directory in the folder.")]
    NoEntry,
    #[error("Another folder has this name.")]
    NameTaken,
    #[error("Something in the folder has this name already.")]
    EntryTaken,
    #[error("{0}")]
    BadPath(&'static str),
    #[error("This is a file and not a directory.")]
    NotAFolder,
    #[error("Something else has this name now. Nothing was erased.")]
    Changed,
    #[error("The erase is not complete yet. Send the same request again to go on.")]
    Unfinished,
    #[error("{0}")]
    NoSpace(&'static str),
    #[error("The folder already holds more than this.")]
    LimitBelowUse,
    #[error("{0}")]
    TooMany(&'static str),
    #[error("A part of the folder is erased already. It cannot come back.")]
    EraseBegan,
    #[error("The folder broker does not run.")]
    NotRunning,
    #[error("{0}")]
    InUse(&'static str),
    #[error("The typed name is not the right one.")]
    NotConfirmed,
    #[error(
        "The change is done, but the server could not end the access over the network. Restart the server."
    )]
    StillShared,
    #[error("The server is busy with maintenance or another change. Try again soon.")]
    Busy,
    #[error("{0}")]
    BadRequest(&'static str),
    #[error("A copy reads or fills this folder now.")]
    Copying,
    #[error("No time server has set the clock yet. Try again soon.")]
    Clock,
    #[error("The files are not on the drive. Run the folder check.")]
    Missing,
    #[error("The storage command {0} failed. Run the folder check.")]
    Storage(&'static str),
    #[error("The folder record or a folder could not be read or written.")]
    Io(#[from] std::io::Error),
    #[error("The folder record or the request is not valid.")]
    Json(#[from] serde_json::Error),
}

impl Error {
    fn code(&self) -> &'static str {
        match self {
            Self::NotFound | Self::NoEntry => "not_found",
            Self::NameTaken | Self::EntryTaken => "name_taken",
            Self::BadPath(_) => "bad_path",
            Self::NotAFolder => "not_a_folder",
            Self::Changed => "changed",
            Self::Unfinished => "unfinished",
            Self::NoSpace(_) => "no_space",
            Self::LimitBelowUse => "limit_below_use",
            Self::TooMany(_) => "too_many",
            Self::EraseBegan => "erase_began",
            Self::NotRunning => "not_running",
            Self::InUse(_) => "in_use",
            Self::NotConfirmed => "not_confirmed",
            Self::StillShared => "still_shared",
            Self::Busy => "busy",
            Self::BadRequest(_) | Self::Json(_) => "bad_request",
            Self::Copying => "copying",
            Self::Clock => "clock_not_set",
            Self::Missing => "missing",
            Self::Storage(_) | Self::Io(_) => "failed",
        }
    }
}

type Result<T> = std::result::Result<T, Error>;
