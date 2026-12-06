//! Private local identity of one hardware serial. Lease resources use a separate ledger.

use std::{fmt::Write as _, fs::File, os::unix::fs::MetadataExt as _, path::Path};

use rustix::fs::{FlockOperation, Mode, OFlags, flock, open, openat};
use rustix::io::Errno;
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

use crate::config::private_file;

use super::{PhoneError, new_phone_uuid};

pub(super) fn stable_id(directory: &Path, node: Uuid, serial: &str) -> Result<Uuid, PhoneError> {
    if !private_file::folder_private(directory).unwrap_or_default() {
        return Err(PhoneError::Identity);
    }
    let hold = open(
        directory,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map(File::from)
    .map_err(|_| PhoneError::Identity)?;
    if !private_file::no_grants(&hold).unwrap_or_default() {
        return Err(PhoneError::Identity);
    }
    flock(&hold, FlockOperation::NonBlockingLockExclusive).map_err(|_| PhoneError::Identity)?;
    let mut key = Sha256::new();
    key.update(b"anima Android phone identity v1\0");
    key.update(node.as_bytes());
    key.update(serial);
    let mut name = String::from("android-phone-");
    for byte in key.finalize() {
        write!(name, "{byte:02x}").map_err(|_| PhoneError::Identity)?;
    }
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
    match openat(&hold, &name, flags, Mode::empty()) {
        Ok(file) => return read(&File::from(file)),
        Err(Errno::NOENT) => {}
        Err(_) => return Err(PhoneError::Identity),
    }
    let id = new_phone_uuid()?;
    private_file::write(directory, &name, id.to_string().as_bytes())
        .map_err(|_| PhoneError::Identity)?;
    Ok(id)
}

fn read(file: &File) -> Result<Uuid, PhoneError> {
    let metadata = file.metadata().map_err(|_| PhoneError::Identity)?;
    let owner = private_file::running_user().map_err(|_| PhoneError::Identity)?;
    if !metadata.is_file()
        || private_file::exposed(metadata.mode(), metadata.uid(), owner)
        || !private_file::no_grants(file).unwrap_or_default()
    {
        return Err(PhoneError::Identity);
    }
    let bytes = private_file::read_limited(file, 36).map_err(|_| PhoneError::Identity)?;
    let id = Uuid::try_parse_ascii(&bytes).map_err(|_| PhoneError::Identity)?;
    if id.is_nil() {
        return Err(PhoneError::Identity);
    }
    Ok(id)
}
