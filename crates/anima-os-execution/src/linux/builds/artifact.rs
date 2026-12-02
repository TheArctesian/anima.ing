//! Hand off the stopped builder's output and verify the sealed OCI image.
use nix::{
    fcntl::{OFlag, openat},
    sys::stat::Mode,
    unistd::{Gid, Uid, fchown},
};
use std::{
    fs, io,
    os::unix::fs::{MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _},
    path::Path,
};

use oci_artifact::{Claim, Evidence};
use serde_json::Value;

use super::super::{Error, Result, command};

#[cfg(test)]
mod tests;

pub(super) async fn sealed(work: &Path) -> Result<bool> {
    let path = work.to_str().ok_or(Error::Refused("Invalid build path."))?;
    match command::run("btrfs", &["property", "get", "-ts", path, "ro"])
        .await?
        .trim()
    {
        "ro=true" => Ok(true),
        "ro=false" => Ok(false),
        _ => Err(Error::Refused("The build seal could not be observed.")),
    }
}

pub(super) fn handoff(work: &Path) -> Result<()> {
    let directory = fs::OpenOptions::new()
        .read(true)
        .custom_flags(nix::libc::O_DIRECTORY | nix::libc::O_NOFOLLOW)
        .open(work)?;
    let archive = openat(
        &directory,
        "image.oci",
        OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
        Mode::empty(),
    )
    .map(fs::File::from)
    .map_err(io::Error::from)?;
    let metadata = archive.metadata()?;
    if !metadata.is_file() || metadata.nlink() != 1 {
        return Err(invalid());
    }
    // The stopped builder's cache stays its own. The broker can read the
    // archive and its parent as root with no permission-bypass capability.
    root_private(&archive, 0o400)?;
    root_private(&directory, 0o700)?;
    Ok(())
}

fn root_private(file: &fs::File, mode: u32) -> Result<()> {
    let metadata = file.metadata()?;
    if metadata.uid() != 0 || metadata.gid() != 0 {
        fchown(file, Some(Uid::from_raw(0)), Some(Gid::from_raw(0))).map_err(io::Error::from)?;
    }
    if metadata.mode() & 0o7777 != mode {
        file.set_permissions(fs::Permissions::from_mode(mode))?;
    }
    file.sync_all()?;
    Ok(())
}

pub(super) struct Verified {
    pub digest: String,
    pub bytes: u64,
    pub manifest: String,
    pub provenance: Evidence,
}

pub(super) fn verify(path: &Path, claimed: &Value) -> Result<Verified> {
    open_verified(path, claimed).map(|(verified, _)| verified)
}

pub(super) fn open_verified(path: &Path, claimed: &Value) -> Result<(Verified, fs::File)> {
    let mut file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK)
        .open(path)?;
    let claim = claim(claimed)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.len() != claim.bytes {
        return Err(invalid());
    }
    let verified = oci_artifact::verify(&mut file, claim).map_err(|_| invalid())?;
    Ok((
        Verified {
            digest: claim.archive_digest.to_owned(),
            bytes: claim.bytes,
            manifest: verified.image.digest,
            provenance: verified.provenance,
        },
        file,
    ))
}

fn claim(value: &Value) -> Result<Claim<'_>> {
    Ok(Claim {
        bytes: value["bytes"].as_u64().ok_or_else(invalid)?,
        archive_digest: value["archiveDigest"].as_str().ok_or_else(invalid)?,
        manifest_digest: value["manifestDigest"].as_str().ok_or_else(invalid)?,
    })
}

fn invalid() -> Error {
    Error::Refused("The OCI artifact failed independent integrity checks.")
}
