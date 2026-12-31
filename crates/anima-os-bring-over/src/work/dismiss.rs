//! Take a job off the list, also one that nobody can read any more.
use anima_os_jobs::{Error as JournalError, State};
use std::{fs, io::ErrorKind};
use uuid::Uuid;

use super::{Record, Setting, desk::has_ended, journal_error, now, run::steps::shared, status};
use crate::{Error, Result, engine::staging::Staging, private};

/// # Errors
/// `NotReady`: the job did not end. A job whose record is damaged can always go, unless it runs.
pub fn dismiss(setting: &Setting<'_>, id: Uuid) -> Result<()> {
    let _lock = setting.lock()?;
    let row = status::row(setting, id);
    let (Ok(Some(mut record)), Ok(row)) = (Record::find(setting, id), row) else {
        return discard(setting, id);
    };
    if !has_ended(&row) {
        return Err(Error::NotReady);
    }
    // The record stays for a while, so that a repeated request does not copy again.
    record.dismissed = true;
    record.save(setting)?;
    if row.active() {
        let journal = setting.journal()?;
        journal.dismiss(id, now()).map_err(journal_error)?;
    }
    Ok(())
}

/// The journal first, because it knows whether a worker has the job. The damaged record goes last,
/// so that a second try finds what is still there.
fn discard(setting: &Setting<'_>, id: Uuid) -> Result<()> {
    let journal = setting.journal()?;
    match journal.dismiss(id, now()) {
        Err(JournalError::NotFound) if !setting.record(id).exists() => {
            return Err(Error::NotFound("There is no such copy."));
        }
        Err(JournalError::NotAllowed(State::Queued)) => {
            journal.request_cancel(id, now()).map_err(journal_error)?;
        }
        // It is off the list already.
        Err(JournalError::NotFound | JournalError::NotAllowed(_)) => {}
        other => other.map_err(journal_error)?,
    }
    erase(setting, id)
}

/// Remove all that a job without a good record has left. Nobody knows its shared folder any more,
/// so the private folder is looked for in each one.
pub(super) fn erase(setting: &Setting<'_>, id: Uuid) -> Result<()> {
    private::remove(&setting.secret(id))?;
    for path in setting.host.shelves()? {
        // The list keeps an erased folder until the home network agrees.
        if fs::symlink_metadata(&path).is_err_and(|error| error.kind() == ErrorKind::NotFound) {
            continue;
        }
        if let Some(staging) = Staging::find(shared(&path)?, id, None)? {
            staging.remove()?;
        }
    }
    for left in setting.leftovers(id) {
        private::remove(&left)?;
    }
    private::remove(&setting.cancel(id))?;
    private::remove(&setting.record(id))
}
