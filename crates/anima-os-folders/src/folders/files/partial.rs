//! What a copy into a folder left in a restore point that was made during the copy.
use super::{Entry, erase, refused};
use crate::{Result, budget::Budget, request::Kind, volumes::Volumes};
use rustix::{
    fs::{AtFlags, Dir, unlinkat},
    io::Errno,
};
use std::{ffi::CString, os::fd::OwnedFd, time::Duration};

/// Bring over keeps the files of a job under such a name until the job is complete.
const BRING: &[u8] = b".anima-bring-";

/// The copies that are not complete at the top of a folder.
pub fn copies(top: &OwnedFd) -> Result<Vec<CString>> {
    let mut names = Vec::new();
    for entry in Dir::read_from(top).map_err(refused)? {
        let name = entry.map_err(refused)?.file_name().to_owned();
        if name.as_bytes().starts_with(BRING) {
            names.push(name);
        }
    }
    Ok(names)
}

/// Erase the copies that are not complete at the top of a new folder. No job knows them there, and
/// no person could see or erase them.
pub fn erase_copies(volumes: &impl Volumes, top: &OwnedFd) -> Result<()> {
    for name in copies(top)? {
        match unlinkat(top, &name, AtFlags::empty()) {
            Err(Errno::ISDIR) => {
                let directory = top.try_clone()?;
                // A stop here would lose the whole restore, and the next one would start again.
                let budget = Budget::new(Duration::MAX);
                erase(volumes, &Entry { directory, name }, Kind::Folder, budget)?;
            }
            erased => erased.map_err(refused)?,
        }
    }
    Ok(())
}
