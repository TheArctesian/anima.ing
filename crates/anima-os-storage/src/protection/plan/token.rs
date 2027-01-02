//! Plans that wait for a person. Each is for root only, can be used once and ends after ten
//! minutes. They are in memory, so none outlives a restart.
use std::{
    fmt::Write as _,
    fs::{self, File},
    io::{self, Read as _},
    os::unix::fs::{DirBuilderExt as _, MetadataExt as _},
    path::{Path, PathBuf},
};

use anima_os_maintenance::durable;
use serde::{Deserialize, Serialize};

use super::{super::record::Kind, Basis};
use crate::{Error, Result, records};

const FOLDER: &str = "/run/anima-os/drive-plans";
const MAX_BYTES: u64 = 64 * 1024;
pub const SECONDS: u64 = 600;

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct Waiting {
    pub kind: Kind,
    /// Seconds since this start, which no change of the clock moves.
    ends: u64,
    pub basis: Basis,
    pub system_mib: u64,
}

impl Waiting {
    pub fn new(kind: Kind, now: u64, basis: Basis, system_mib: u64) -> Self {
        Self {
            kind,
            ends: now.saturating_add(SECONDS),
            basis,
            system_mib,
        }
    }

    pub fn valid(&self, kind: Kind, now: u64) -> bool {
        self.kind == kind && now < self.ends
    }
}

/// Seconds since this start.
pub fn uptime() -> Result<u64> {
    fs::read_to_string("/proc/uptime")?
        .split('.')
        .next()
        .and_then(|seconds| seconds.parse().ok())
        .ok_or(Error::Refused("The clock of the kernel cannot be read."))
}

pub fn keep(waiting: &Waiting) -> Result<String> {
    let folder = folder()?;
    remove_old(&folder, waiting.ends.saturating_sub(SECONDS))?;
    let mut random = [0_u8; 32];
    File::open("/dev/urandom")?.read_exact(&mut random)?;
    let token = hex(&random);
    durable::replace(
        &folder.join(format!("{token}.json")),
        &serde_json::to_vec(waiting)?,
        0o600,
    )?;
    Ok(token)
}

/// Take a plan. It is gone before it is read, so it cannot be used twice.
pub fn take(token: &str) -> Result<Option<Waiting>> {
    if !well_formed(token) {
        return Ok(None);
    }
    let folder = folder()?;
    let claimed = folder.join(format!("{token}.taken"));
    match fs::rename(folder.join(format!("{token}.json")), &claimed) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    }
    let bytes = records::protected(&claimed, MAX_BYTES);
    fs::remove_file(&claimed)?;
    Ok(bytes?.and_then(|bytes| serde_json::from_slice(&bytes).ok()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        // Writing to a `String` cannot fail.
        let _ = write!(text, "{byte:02x}");
        text
    })
}

fn well_formed(token: &str) -> bool {
    token.len() == 64
        && token
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn folder() -> Result<PathBuf> {
    let folder = Path::new(FOLDER);
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let found = fs::symlink_metadata(folder)?;
    if !found.is_dir() || found.uid() != 0 || found.mode() & 0o077 != 0 {
        return Err(Error::Refused("The folder of the drive plans is unsafe."));
    }
    Ok(folder.to_path_buf())
}

fn remove_old(folder: &Path, now: u64) -> Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let current = records::protected(&path, MAX_BYTES)
            .ok()
            .flatten()
            .and_then(|bytes| serde_json::from_slice::<Waiting>(&bytes).ok())
            .is_some_and(|waiting| now < waiting.ends);
        if !current {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_token_of_this_program_becomes_a_file_name() {
        assert!(well_formed(&"a0".repeat(32)));
        for token in ["", "../../etc/passwd", &"A0".repeat(32), &"a".repeat(63)] {
            assert!(!well_formed(token));
        }
    }
}
