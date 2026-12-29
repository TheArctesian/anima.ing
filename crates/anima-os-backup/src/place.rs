//! A place that holds copies, and the secrets that open it.
use std::{
    ffi::OsString,
    fmt, fs, io,
    net::{SocketAddr, TcpStream},
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
    time::Duration,
};

use crate::failure::{Failure, Reason};

mod drive;

pub use drive::{Drive, DriveId, Mounts};

const ANSWER: Duration = Duration::from_secs(5);

/// A value that is never shown: it has no `Display` or `Serialize`, and `Debug` hides it.
#[derive(Clone)]
pub struct Secret(OsString);

impl Secret {
    #[must_use]
    pub fn new(value: impl Into<OsString>) -> Self {
        Self(value.into())
    }

    pub(crate) fn expose(&self) -> OsString {
        self.0.clone()
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Secret(hidden)")
    }
}

#[derive(Debug, Clone)]
pub struct Login {
    pub user: String,
    pub password: Secret,
}

#[derive(Debug, Clone)]
pub enum Location {
    /// A folder on a mounted drive or network share.
    Folder { folder: PathBuf, drive: Drive },
    /// A restic REST server on the private link.
    Server {
        address: SocketAddr,
        repository: String,
        login: Login,
    },
}

#[derive(Debug, Clone)]
pub struct Place {
    pub location: Location,
    pub password_file: PathBuf,
    /// Nothing at the place may change, not even a lock file of restic.
    pub read_only: bool,
}

impl Place {
    pub(crate) fn repository(&self) -> OsString {
        match &self.location {
            Location::Folder { folder, .. } => folder.clone().into(),
            Location::Server {
                address,
                repository,
                ..
            } => format!("rest:http://{address}/{repository}/").into(),
        }
    }

    pub(crate) fn environment(&self) -> Vec<(&'static str, OsString)> {
        let mut variables = vec![
            ("RESTIC_REPOSITORY", self.repository()),
            ("RESTIC_PASSWORD_FILE", self.password_file.clone().into()),
        ];
        if let Location::Server { login, .. } = &self.location {
            variables.push(("RESTIC_REST_USERNAME", login.user.clone().into()));
            variables.push(("RESTIC_REST_PASSWORD", login.password.expose()));
        }
        variables
    }

    /// The place answers and its key file is private. This tells "unplugged" from "empty": restic
    /// answers the same for both.
    pub(crate) fn ready(&self) -> Result<(), Failure> {
        self.valid()?;
        match &self.location {
            Location::Folder { folder, .. } if !folder.is_dir() => Err(Reason::TargetAway.into()),
            Location::Folder { .. } => Ok(()),
            Location::Server { address, .. } => answers(*address),
        }
    }

    /// The place can take new copies and holds nothing yet.
    pub(crate) fn vacant(&self) -> Result<(), Failure> {
        self.valid()?;
        match &self.location {
            Location::Folder { folder, .. } => vacant_folder(folder),
            Location::Server { address, .. } => answers(*address),
        }
    }

    fn valid(&self) -> Result<(), Failure> {
        let named = match &self.location {
            Location::Folder { folder, .. } => folder.is_absolute(),
            Location::Server { repository, .. } => {
                !repository.is_empty()
                    && repository
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            }
        };
        if !named {
            return Err(Failure::refused("The backup place is not valid."));
        }
        private(&self.password_file)
    }
}

fn answers(address: SocketAddr) -> Result<(), Failure> {
    TcpStream::connect_timeout(&address, ANSWER)
        .map(drop)
        .map_err(|_| Reason::TargetAway.into())
}

fn vacant_folder(folder: &Path) -> Result<(), Failure> {
    match fs::read_dir(folder) {
        Ok(mut entries) => match entries.next() {
            None => Ok(()),
            Some(_) => Err(Failure::refused("The chosen folder is not empty.")),
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if folder.parent().is_some_and(Path::is_dir) {
                Ok(())
            } else {
                Err(Reason::TargetAway.into())
            }
        }
        Err(_) => Err(Failure::refused("The chosen folder cannot be used.")),
    }
}

fn private(file: &Path) -> Result<(), Failure> {
    let found = fs::symlink_metadata(file)
        .map_err(|_| Failure::new(Reason::NeedsPerson, "The key of this place is missing."))?;
    if found.is_file() && found.permissions().mode().trailing_zeros() >= 6 {
        Ok(())
    } else {
        Err(Failure::internal(
            "The key file of this place is not private.",
        ))
    }
}
