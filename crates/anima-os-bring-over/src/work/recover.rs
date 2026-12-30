//! After a start of the server: jobs go on where they were, and nothing of ended ones stays.
use anima_os_jobs::{Error as JournalError, Journal, State};
use uuid::Uuid;

use super::{
    Phase, Record, Setting,
    desk::{has_ended, stops},
    dismiss::erase,
    journal_error, now,
    run::clear,
};
use crate::{Error, Result, private};

const KINDS: [&str; 8] = [
    "json", "secret", "finished", "pause", "placing", "trouble", "cancel", "pending",
];

/// # Errors
/// The records cannot be read or written.
pub fn recover(setting: &Setting<'_>) -> Result<()> {
    let _lock = setting.lock()?;
    let journal = setting.journal()?;
    journal.recover(now()).map_err(journal_error)?;
    let (records, damaged) = Record::all(setting)?;
    for mut record in records {
        let row = match journal.get(record.id) {
            Err(JournalError::NotFound) => None,
            other => Some(other.map_err(journal_error)?),
        };
        let ending = matches!(record.phase, Phase::Ending(_));
        match row {
            Some(row) if !has_ended(&row) => {
                settle(setting, &mut record)?;
                // The unit stopped before the journal knew that the job is ready.
                let untold = record.phase == Phase::Ready && row.state == State::Interrupted;
                if record.wanted || stops(setting, &row) || ending || untold {
                    setting.launch(record.id, || Ok(()))?;
                }
            }
            row => {
                private::remove(&setting.secret(record.id))?;
                clear(setting, &mut record)?;
                if row.is_none() && record.staging.is_none() {
                    private::remove(&setting.record(record.id))?;
                } else {
                    record.save(setting)?;
                }
            }
        }
    }
    for id in &damaged {
        // One that a person did not dismiss stays, so that the list can speak of it.
        let shown = match journal.get(*id) {
            Err(JournalError::NotFound) => false,
            other => other.map_or(true, |row| row.active()),
        };
        if !shown && let Err(error) = erase(setting, *id) {
            eprintln!(
                "anima-os-bring-over: a part of {id} stays: {}",
                error.code()
            );
        }
    }
    remove_strays(setting, &damaged)
}

/// Bring back the wishes of a job that did not end.
fn settle(setting: &Setting<'_>, record: &mut Record) -> Result<()> {
    if setting.kept_cancel(record.id).exists() {
        std::fs::File::create(setting.cancel(record.id)).map_err(Error::at_records)?;
    }
    let wanted = match record.phase {
        // One that rests in the middle of a step would wait for ever.
        Phase::Checking | Phase::Placing => true,
        Phase::Ready => false,
        Phase::Copying | Phase::Ending(_) => record.wanted,
    };
    if record.wanted != wanted {
        record.wanted = wanted;
        record.save(setting)?;
    }
    Ok(())
}

/// A `start` was killed before the job was in the journal. Its request got no answer, and nobody
/// could end the job, so its password would stay.
fn is_unborn(journal: &Journal, record: &Record) -> bool {
    record.is_new() && matches!(journal.get(record.id), Err(JournalError::NotFound))
}

/// Remove what killed starts have left. The caller holds the lock, so that no `start` runs now.
pub(super) fn remove_unborn(setting: &Setting<'_>, journal: &Journal) -> Result<()> {
    for record in Record::all(setting)?.0 {
        if is_unborn(journal, &record) {
            remove(setting, record.id)?;
        }
    }
    Ok(())
}

/// The record goes last, so that a second try finds what is still there.
fn remove(setting: &Setting<'_>, id: Uuid) -> Result<()> {
    private::remove(&setting.secret(id))?;
    private::remove(&setting.file(id, "pending"))?;
    private::remove(&setting.record(id))
}

/// Remove files of ours whose record is gone, and those of a write that a power loss stopped.
fn remove_strays(setting: &Setting<'_>, damaged: &[Uuid]) -> Result<()> {
    for entry in std::fs::read_dir(&setting.state).map_err(Error::at_records)? {
        let entry = entry.map_err(Error::at_records)?;
        let name = entry.file_name();
        let Some((id, kind)) = name.to_str().and_then(|name| name.split_once('.')) else {
            continue;
        };
        let Ok(id) = Uuid::parse_str(id) else {
            continue;
        };
        let known = setting.record(id).exists() && !damaged.contains(&id);
        let stray = !known && kind != "json";
        if KINDS.contains(&kind) && (kind == "pending" || stray) {
            private::remove(&entry.path())?;
        }
    }
    Ok(())
}
