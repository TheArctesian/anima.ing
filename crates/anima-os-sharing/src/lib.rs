//! People, their passwords, and the folders that they open on the home network over SMB 3.
//!
//! One record says who may open what. The files of Samba and the rules of the network gate are made
//! from it each time, and nothing else is ever read back.
#![cfg(target_os = "linux")]

mod answer;
pub mod broker;
mod host;
mod names;
mod network;
mod people;
mod plan;
mod request;
mod sharing;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("There is no such person or folder.")]
    NotFound,
    #[error("Another person has this name.")]
    NameTaken,
    #[error("Choose a name of 1 to 32 letters, digits, spaces and the signs - _ . '")]
    BadName,
    #[error("The network cannot show the name of this folder. Rename the folder first.")]
    BadFolderName,
    #[error("Choose a password of 12 to 128 characters.")]
    BadPassword,
    #[error("This password is easy to guess. Take several words that do not belong together.")]
    WeakPassword,
    #[error("The server holds at most 32 people.")]
    TooMany,
    #[error("The folder is in Removed. Put it back first.")]
    InUse,
    #[error("The typed name is not the right one.")]
    NotConfirmed,
    #[error("The server is not on this network now.")]
    Changed,
    #[error("The server could not end the open connections. Restart the server.")]
    StillOpen,
    #[error("This server has people already. Remove them first, or add the others by hand.")]
    HasPeople,
    #[error(
        "The people in this copy are damaged or from a newer version of Anima OS. Nobody was added."
    )]
    BadCopy,
    #[error("Samba left something that this program cannot remove.")]
    Unclean,
    #[error("Sharing does not run on this server.")]
    NotRunning,
    #[error("{0}")]
    BadRequest(&'static str),
    #[error("The command {0} failed.")]
    Command(&'static str),
    #[error("The record of the people is damaged or from a newer version of Anima OS.")]
    Damaged,
    #[error("The folders of the server cannot be read.")]
    Folders(#[from] anima_os_folders::Error),
    #[error("A record or a command of the server could not be used.")]
    Io(#[from] std::io::Error),
}

impl Error {
    fn code(&self) -> &'static str {
        match self {
            Self::NotFound => "not_found",
            Self::NameTaken => "name_taken",
            Self::BadName => "bad_name",
            Self::BadFolderName => "bad_folder_name",
            Self::BadPassword => "bad_password",
            Self::WeakPassword => "weak_password",
            Self::TooMany => "too_many",
            Self::InUse => "in_use",
            Self::NotConfirmed => "not_confirmed",
            Self::Changed => "changed",
            Self::StillOpen => "still_open",
            Self::HasPeople => "has_people",
            Self::BadCopy => "bad_copy",
            Self::NotRunning => "not_running",
            Self::BadRequest(_) => "bad_request",
            Self::Command(_) | Self::Unclean | Self::Damaged | Self::Folders(_) | Self::Io(_) => {
                "failed"
            }
        }
    }
}

type Result<T> = std::result::Result<T, Error>;
