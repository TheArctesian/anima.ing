//! H128. Before stopping a local Hub, require the exact local cluster to have crossed 1134.
//! Only an empty root without a unit can start without an existing ledger.

use std::fs;
use std::io;
use std::path::Path;

use super::install::{InstallError, Request};
use crate::programs::{self, digest};
use crate::{Carried, Folders};

mod probe;

fn absent(path: &Path) -> bool {
    path.symlink_metadata()
        .is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
}

fn only(directory: &Path, allowed: &[&Path]) -> bool {
    fs::read_dir(directory).is_ok_and(|mut entries| {
        entries.all(|entry| entry.is_ok_and(|found| allowed.contains(&found.path().as_path())))
    })
}

fn empty(request: &Request<'_>) -> bool {
    let folders = request.folders;
    absent(&request.unit_file()) && only(folders.root(), &[&folders.change_lock()])
}

// A denied update leaves the staged copy inert. On the next launch, use it
// only to repeat the read. Never promote a copy left over from another attempt.
pub(super) fn before_copy(request: &Request<'_>, source: &Carried) -> Result<bool, InstallError> {
    if empty(request) {
        return Ok(true);
    }
    let folders = request.folders;
    probe::owner_url(folders).map_err(|_| InstallError::HistoryHold)?;
    let staged = Carried::installed_in(&folders.programs_being_copied());
    if crate::account::trusted(folders, &staged.program(crate::members::HUB)).is_ok()
        && digest::of(&staged)
            .is_ok_and(|actual| digest::of(source).is_ok_and(|wanted| actual == wanted))
    {
        probe::check(folders, &staged)?;
    }
    Ok(false)
}

pub(super) fn before_stop(
    request: &Request<'_>,
    source: &Carried,
    empty: bool,
) -> Result<(), InstallError> {
    let folders = request.folders;
    let staged = folders.programs_being_copied();
    if empty
        && absent(&request.unit_file())
        && only(
            folders.root(),
            &[&folders.change_lock(), &folders.all_programs()],
        )
        && only(&folders.all_programs(), &[&staged])
    {
        return Ok(());
    }
    matching(folders, source, &staged)
}

// A digest file alone cannot prove what will run. Re-hash the actual tree and refuse
// a different build before it can receive the owner URL or become the current copy.
pub(super) fn matching(
    folders: &Folders,
    source: &Carried,
    existing: &Path,
) -> Result<(), InstallError> {
    let existing = Carried::installed_in(existing);
    if digest::of(source)? != digest::of(&existing)? {
        return Err(InstallError::HistoryHold);
    }
    probe::check(folders, &existing)
}

pub(super) fn recover(folders: &Folders, source: &Carried) -> Result<(), InstallError> {
    let previous = folders.programs_replaced();
    if absent(&folders.programs()) && !absent(&previous) {
        matching(folders, source, &previous)?;
        programs::recover(folders)?;
    }
    Ok(())
}

#[cfg(all(test, unix))]
pub(super) mod fixture;
