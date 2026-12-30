//! After a start of the server: jobs go on where they were, and nothing of ended ones stays.
use uuid::Uuid;

use super::{
    Phase, Record, Setting, desk::has_ended, dismiss::erase, journal_error, now, run::clear,
};
use crate::{Error, Result, private};

const KINDS: [&str; 7] = [
    "json", "secret", "finished", "pause", "placing", "trouble", "pending",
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
            Err(anima_os_jobs::Error::NotFound) => None,
            other => Some(other.map_err(journal_error)?),
        };
        let ending = matches!(record.phase, Phase::Ending(_));
        match row {
            Some(row) if !has_ended(&row) => {
                if record.wanted || row.cancel_requested || ending {
                    setting.host.launch(record.id)?;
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
            Err(anima_os_jobs::Error::NotFound) => false,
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
