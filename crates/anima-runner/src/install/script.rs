//! The script of an install (K12 Section 6, BOT-062): its checksum before anything runs, its
//! stage by the helper `stage` as the install user, and its read from the pipe.

use std::{
    io::{self, Write as _},
    os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _},
    path::Path,
};

use sha2::{Digest as _, Sha256};

use super::Cause;

/// The largest script that the runner downloads.
pub const LARGEST_SCRIPT: usize = 4 * 1024 * 1024;

/// Checks the script against the checksum of the recipe.
///
/// # Errors
/// [`Cause::Checksum`] on a difference.
pub fn verify(script: &[u8], sha256: &[u8; 32]) -> Result<(), Cause> {
    if Sha256::digest(script).as_slice() == sha256 {
        Ok(())
    } else {
        Err(Cause::Checksum)
    }
}

/// The helper `stage`, as the install user: checks the script of `input` again and writes it,
/// mode `0500`, into the folder of the version, which it makes `0755`.
///
/// # Errors
/// [`Cause::Checksum`] or [`Cause::Folder`].
pub fn stage(folder: &Path, sha256: &[u8; 32], script: &[u8]) -> Result<(), Cause> {
    verify(script, sha256)?;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o755)
        .create(folder)
        .map_err(|_| Cause::Folder)?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o500)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(folder.join(".install.sh"))
        .map_err(|error| {
            if error.raw_os_error() == Some(28) {
                Cause::Disk
            } else {
                Cause::Folder
            }
        })?;
    file.write_all(script).map_err(|_| Cause::Disk)
}

/// The SHA-256 that the helper `stage` gets as 64 hex digits.
#[must_use]
pub fn parse_sha256(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 {
        return None;
    }
    let mut bytes = [0_u8; 32];
    for (at, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(hex.get(at * 2..at * 2 + 2)?, 16).ok()?;
    }
    Some(bytes)
}

/// Reads at most [`LARGEST_SCRIPT`] bytes of a script from `input`.
///
/// # Errors
/// [`Cause::TooLarge`] or [`Cause::Folder`].
pub fn read_script(input: &mut impl io::Read) -> Result<Vec<u8>, Cause> {
    use io::Read as _;
    let mut script = Vec::new();
    let limit = u64::try_from(LARGEST_SCRIPT + 1).unwrap_or(u64::MAX);
    input
        .take(limit)
        .read_to_end(&mut script)
        .map_err(|_| Cause::Folder)?;
    if script.len() > LARGEST_SCRIPT {
        Err(Cause::TooLarge)
    } else {
        Ok(script)
    }
}
