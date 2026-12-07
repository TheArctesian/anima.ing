//! The settings of the jobs program: a file that only root can write, which the admin step
//! `anima-daemon jobs on` makes (PRO-065). The hub names none of them (K10 Section 3).

use std::{
    fs,
    net::IpAddr,
    os::unix::fs::MetadataExt as _,
    path::{Path, PathBuf},
};

use daemon_core::work::container::{Image, MachineLimits};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    /// The one user whose connections the jobs program takes: the user of the daemon.
    pub daemon_uid: u32,
    /// The image of each job, by its digest.
    pub image: Image,
    /// The rootless container runtime.
    pub podman: PathBuf,
    #[serde(default)]
    pub limits: MachineLimits,
    /// The addresses of the hub on the day of `jobs on`, which the network rule always denies
    /// (PRO-064); the daemon gives the current ones before each job.
    #[serde(default)]
    pub hub: Vec<IpAddr>,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cannot read the settings: {0}")]
    Read(#[from] std::io::Error),
    #[error("the settings file must be a file of root that only root can write")]
    Owner,
    #[error("the settings are not valid: {0}")]
    Shape(#[from] serde_json::Error),
}

impl Settings {
    /// Reads the settings, after a check that a job or the daemon cannot have written them.
    ///
    /// # Errors
    /// When the file cannot be read, is not a file of root that only root can write, or does not
    /// hold valid settings.
    pub fn read(path: &Path) -> Result<Self, Error> {
        let metadata = fs::symlink_metadata(path)?;
        if !metadata.is_file() || metadata.uid() != 0 || metadata.mode() & 0o022 != 0 {
            return Err(Error::Owner);
        }
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }
}
