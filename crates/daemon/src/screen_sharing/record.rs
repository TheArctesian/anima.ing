//! What the daemon remembers of the last password that it wrote into `krfbrc`: its SHA-256 only,
//! in the file `screen-sharing` of the daemon's folder, mode 0600 (LVS-006). `krfbrc` holds the
//! password itself in a form that anybody can reverse, so the digest gives nothing more away.

use sha2::{Digest as _, Sha256};

use crate::config::home::{Home, HomeError};
use crate::config::private_file::{self, PrivateFileError};

const FILE: &str = "screen-sharing";

#[derive(Debug, thiserror::Error)]
pub enum RecordError {
    #[error("{0}")]
    Home(#[from] HomeError),
    #[error("the record of the VNC password: {0}")]
    File(#[from] PrivateFileError),
}

#[derive(Clone, Debug)]
pub struct Record {
    home: Home,
}

impl Record {
    #[must_use]
    pub const fn at(home: Home) -> Self {
        Self { home }
    }

    /// Remembers `password` as the one that `krfbrc` holds now.
    ///
    /// # Errors
    /// [`RecordError`] when the folder or the file cannot be written.
    pub fn keep(&self, password: &str) -> Result<(), RecordError> {
        self.home.ensure()?;
        private_file::write(self.home.dir(), FILE, &digest(password))?;
        Ok(())
    }

    /// Whether the daemon ever wrote a password into `krfbrc`.
    #[must_use]
    pub fn is_kept(&self) -> bool {
        self.home.dir().join(FILE).is_file()
    }

    /// Whether `stored`, the password that `krfbrc` holds now, is not the one the daemon wrote
    /// last; `false` when the daemon never wrote one.
    ///
    /// # Errors
    /// [`RecordError`] when the record cannot be read.
    pub fn drifted(&self, stored: Option<&str>) -> Result<bool, RecordError> {
        let Some(kept) = private_file::read(&self.home.dir().join(FILE))? else {
            return Ok(false);
        };
        Ok(stored.is_none_or(|password| digest(password).as_slice() != kept.as_slice()))
    }
}

fn digest(password: &str) -> [u8; 32] {
    Sha256::digest(password.as_bytes()).into()
}
