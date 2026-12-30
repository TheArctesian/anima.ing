use std::io;

use rustix::io::Errno;

/// Why a person stops a copy that runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wish {
    Pause,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("Only an address in your own network can be used.")]
    NotPrivate,
    #[error("The server at this address does not answer.")]
    NoAnswer,
    #[error("The server did not accept the name and the password.")]
    SignInRefused,
    #[error("The server is too old for a safe connection. Copy from its drive instead.")]
    OldProtocol,
    #[error("{0}")]
    NotFound(&'static str),
    #[error("The shared folder has something with this name already.")]
    NameTaken,
    #[error("The drive of this server has too little space.")]
    NoSpace,
    #[error("The shared folder has reached its limit. Raise the limit and go on.")]
    FolderFull,
    #[error("The program of the shared folders does not answer. Try again soon.")]
    FoldersUnavailable,
    #[error("A part to leave out is not at the source any more.")]
    PartGone,
    #[error("Files changed at the source during the copy.")]
    SourceChanged,
    #[error("The source went away or cannot be read.")]
    SourceGone,
    #[error(
        "This drive was not ejected. Connect it to the computer it came from, or to another Linux computer, eject it there, then try again."
    )]
    NotClosedWell,
    #[error("{0}")]
    Busy(&'static str),
    #[error("{0}")]
    BadPath(&'static str),
    #[error("The copy cannot do this now.")]
    NotReady,
    #[error("{0}")]
    TooMany(&'static str),
    #[error("The drive of this server gave back other bytes than it got. Check the drive.")]
    BadChecksum,
    #[error("The shared folder does not exist any more.")]
    FolderGone,
    #[error("{0}")]
    BadRequest(&'static str),
    #[error("The shared folder cannot be written.")]
    Folder,
    #[error("The records of the copies cannot be read or written.")]
    Records,
    #[error("{0}")]
    Failed(&'static str),
    /// Only inside the program: the work stopped because a person asked for it.
    #[error("The copy was stopped.")]
    Stopped(Wish),
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotPrivate => "not_private",
            Self::NoAnswer => "no_answer",
            Self::SignInRefused => "sign_in_refused",
            Self::OldProtocol => "old_protocol",
            Self::NotFound(_) | Self::PartGone | Self::FolderGone => "not_found",
            Self::NameTaken => "name_taken",
            Self::NoSpace | Self::FolderFull => "no_space",
            Self::FoldersUnavailable => "folders_unavailable",
            Self::SourceChanged => "source_changed",
            Self::SourceGone => "source_gone",
            Self::NotClosedWell => "not_closed_well",
            Self::Busy(_) => "busy",
            Self::BadPath(_) => "bad_path",
            Self::NotReady => "not_ready",
            Self::TooMany(_) => "too_many",
            Self::BadChecksum => "bad_checksum",
            Self::BadRequest(_) => "bad_request",
            Self::Folder | Self::Records | Self::Failed(_) | Self::Stopped(_) => "failed",
        }
    }

    /// How often the same step may be tried again by itself: it can succeed soon with no act of a
    /// person.
    #[must_use]
    pub const fn tries(self) -> u32 {
        match self {
            Self::NoAnswer | Self::SourceGone | Self::FoldersUnavailable | Self::Busy(_) => 30,
            Self::SourceChanged => 5,
            _ => 0,
        }
    }

    /// The trouble is at this server, so a copy that began cannot go on later either.
    #[must_use]
    pub const fn ends_a_copy(self) -> bool {
        matches!(
            self,
            Self::NoSpace | Self::NameTaken | Self::BadChecksum | Self::FolderGone | Self::Folder
        )
    }

    /// An error of a file at the source, which other people can change at each moment.
    pub(crate) fn at_source(error: impl Into<io::Error>) -> Self {
        match error.into().raw_os_error().map(Errno::from_raw_os_error) {
            Some(
                Errno::NOENT
                | Errno::NOTDIR
                | Errno::ISDIR
                | Errno::LOOP
                | Errno::XDEV
                | Errno::ACCESS
                | Errno::PERM
                | Errno::STALE,
            ) => Self::SourceChanged,
            _ => Self::SourceGone,
        }
    }

    /// An error of a file in the shared folder.
    pub(crate) fn at_folder(error: impl Into<io::Error>) -> Self {
        let error = error.into();
        let errno = error.raw_os_error().map(Errno::from_raw_os_error);
        match errno {
            Some(Errno::NOSPC) => return Self::NoSpace,
            // Only the folder is full, and the drive still has room.
            Some(Errno::DQUOT) => return Self::FolderFull,
            _ => {}
        }
        // The kind holds no name of a file.
        eprintln!("anima-os-bring-over: the shared folder: {}", error.kind());
        Self::Folder
    }

    /// An error of the records of this program.
    pub(crate) fn at_records(error: impl Into<io::Error>) -> Self {
        let error = error.into();
        let errno = error.raw_os_error().map(Errno::from_raw_os_error);
        if matches!(errno, Some(Errno::NOSPC | Errno::DQUOT)) {
            return Self::NoSpace;
        }
        eprintln!("anima-os-bring-over: the records: {}", error.kind());
        Self::Records
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_limit_is_not_a_full_drive() {
        let limit = Error::at_folder(Errno::DQUOT);
        let drive = Error::at_folder(Errno::NOSPC);
        assert_eq!((limit, drive), (Error::FolderFull, Error::NoSpace));
        assert_eq!(limit.code(), drive.code());
        assert!(drive.ends_a_copy() && !limit.ends_a_copy());
    }
}
