//! What a person asks for. Each request changes a record and leaves the work to the unit.
use anima_os_jobs::{AfterRestart, Draft, Journal, Record as Row, State, Subject};
use uuid::Uuid;

use super::{
    NOTHING_LEFT, Origin, Outcome, Phase, Problem, Record, Setting, journal_error, name, now,
    recover::remove_unborn, status,
};
use crate::{
    Error, Result, address,
    host::Host,
    path::require_apart,
    private,
    request::{Password, Source, Start},
};

/// Jobs that did not end. Each can keep a password and a part of a copy.
const OPEN: usize = 16;

/// Find the source, and fix the address of a server for the whole use.
///
/// # Errors
/// The drive is not there or may not be used, or the address is not in the own network.
pub(super) fn origin(host: &dyn Host, source: &Source) -> Result<Origin> {
    source.require_plain()?;
    match source {
        Source::Drive { id } => {
            let mut drives = host.drives()?.into_iter();
            let known = drives.find(|drive| drive.usable && drive.id.as_ref() == Some(id));
            let drive = known.ok_or(Error::NotFound(
                "This drive is not connected or cannot be used.",
            ))?;
            Ok(Origin::Drive {
                id: id.clone(),
                name: drive.name,
            })
        }
        Source::Server { address, name, .. } => Ok(Origin::Server {
            address: address::pin(address, |name| host.resolve(name))?,
            typed: address.trim().to_owned(),
            user: name.clone().filter(|name| !name.is_empty()),
        }),
    }
}

/// Add a job and begin its check. The same request again gives the same job.
///
/// # Errors
/// The source or the folder cannot be used, or too many jobs are open.
pub fn start(setting: &Setting<'_>, request: Start) -> Result<Uuid> {
    let id = request.request_id;
    if id.is_nil() {
        return Err(Error::BadRequest("The request has no identifier."));
    }
    require_apart(&request.items)?;
    let whole = request.items.iter().any(|pick| pick.path.is_whole());
    if whole && matches!(request.source, Source::Server { .. }) {
        return Err(Error::BadPath("Choose a share of the server."));
    }
    if repeated(setting, &request)? {
        return Ok(id);
    }
    // Names can take seconds, so other requests do not wait for them.
    let from = origin(setting.host, &request.source)?;
    let shelf = setting.host.shelf(request.folder)?;
    if shelf.removed {
        return Err(Error::FolderGone);
    }
    let _lock = setting.lock()?;
    if repeated(setting, &request)? {
        return Ok(id);
    }
    let _short = setting.host.short_step()?;
    let journal = setting.journal()?;
    remove_unborn(setting, &journal)?;
    let rows = journal.list().map_err(journal_error)?;
    if rows.iter().filter(|row| !has_ended(row)).count() >= OPEN {
        return Err(Error::TooMany(
            "Too many copies are open. Finish or cancel one.",
        ));
    }
    let subject = subject(from.name(), &shelf.name)?;
    let password = match request.source {
        Source::Server { password, .. } => password,
        Source::Drive { .. } => None,
    };
    let mut record = Record::new(id, from, request.items, request.folder);
    record.has_password = password.is_some();
    // The record first: what it does not name, nobody would clean up.
    let draft = Draft {
        id,
        kind: name("copy")?,
        subject,
        after_restart: AfterRestart::Resume,
    };
    let create = || {
        let created = record.save(setting).and_then(|()| {
            if let Some(password) = password.as_ref().map(Password::expose) {
                private::replace(&setting.secret(id), password.as_bytes())?;
            }
            journal.create(draft, now()).map_err(journal_error)
        });
        if let Err(error) = created {
            // Without a job nobody would ever delete the password.
            private::remove(&setting.secret(id))?;
            private::remove(&setting.record(id))?;
            return Err(error);
        }
        Ok(())
    };
    setting.launch(id, create)?;
    Ok(id)
}

/// Whether this request made a job already. When its unit never started, it starts now.
fn repeated(setting: &Setting<'_>, request: &Start) -> Result<bool> {
    let Some(record) = Record::find(setting, request.request_id)? else {
        return Ok(false);
    };
    let row = match setting.journal()?.get(record.id) {
        Err(anima_os_jobs::Error::NotFound) => return Ok(false),
        other => other.map_err(journal_error)?,
    };
    let source = match (&record.from, &request.source) {
        (Origin::Drive { id, .. }, Source::Drive { id: other }) => id == other,
        (Origin::Server { typed, user, .. }, Source::Server { address, name, .. }) => {
            let name = name.as_ref().filter(|name| !name.is_empty());
            typed == address.trim() && user.as_ref() == name
        }
        _ => false,
    };
    if !source || record.picks != request.items || record.folder != request.folder {
        return Err(Error::BadRequest("This request belongs to another copy."));
    }
    if row.state == State::Queued {
        setting.launch(record.id, || Ok(()))?;
    }
    Ok(true)
}

/// What the journal shows for the job. It can hold only some characters.
fn subject(from: &str, to: &str) -> Result<Subject> {
    let plain = |text: &str| -> String {
        let letters = text
            .chars()
            .filter(|letter| letter.is_alphanumeric() || " .-_:".contains(*letter));
        letters.take(50).collect()
    };
    format!("{} to {}", plain(from), plain(to))
        .try_into()
        .map_err(journal_error)
}

pub(super) fn has_ended(row: &Row) -> bool {
    matches!(
        row.state,
        State::Succeeded | State::Failed | State::Cancelled
    )
}

/// A person cancelled the job, and the unit did not end it yet.
pub(super) fn stops(setting: &Setting<'_>, row: &Row) -> bool {
    !has_ended(row) && (row.cancel_requested || setting.cancel(row.id).exists())
}

struct Open {
    journal: Journal,
    row: Row,
    record: Record,
}

fn open(setting: &Setting<'_>, id: Uuid) -> Result<Open> {
    let journal = setting.journal()?;
    Ok(Open {
        row: status::row(setting, id)?,
        record: Record::load(setting, id)?,
        journal,
    })
}

/// A person saw the check and wants the copy.
///
/// # Errors
/// `NotReady`: the check has not ended well. `NoSpace`: it does not fit. `Busy`: another copy runs.
/// `NotFound`: the source has nothing of the choice any more.
pub fn approve(setting: &Setting<'_>, id: Uuid) -> Result<()> {
    let _lock = setting.lock()?;
    let Open {
        row, mut record, ..
    } = open(setting, id)?;
    let rests = row.state == State::Waiting;
    if rests && record.error == Some(Problem::from(NOTHING_LEFT)) {
        return Err(NOTHING_LEFT);
    }
    let before = record.clone();
    let kept = record.kept;
    let Some(check) = record
        .check
        .as_mut()
        .filter(|_| rests && record.phase == Phase::Ready)
    else {
        return Err(Error::NotReady);
    };
    // The person can have made room since the check.
    let shelf = setting.host.shelf(record.folder)?;
    if shelf.removed {
        return Err(Error::FolderGone);
    }
    check.compare(shelf.free, kept);
    if check.fits == Some(false) {
        return Err(Error::NoSpace);
    }
    require_no_other(setting, id)?;
    let _short = setting.host.short_step()?;
    // The progress and the wishes of the last pass are not those of this one.
    private::remove(&setting.progress(id))?;
    private::remove(&setting.pause(id))?;
    record.phase = Phase::Copying;
    record.wanted = true;
    record.changed = None;
    record.done = None;
    record.error = None;
    let started = setting.launch(id, || record.save(setting));
    started.inspect_err(|_| {
        // When this fails too, the next start of the server begins the copy.
        let _ = before.save(setting);
    })
}

/// Whether the job has a unit, or gets one in a moment.
const fn goes_on(state: State) -> bool {
    matches!(state, State::Queued | State::Running)
}

fn require_no_other(setting: &Setting<'_>, id: Uuid) -> Result<()> {
    for other in Record::all(setting)?.0 {
        let copies = matches!(other.phase, Phase::Copying | Phase::Placing);
        if other.id == id || !copies || !other.wanted {
            continue;
        }
        let state = status::row(setting, other.id).map(|row| row.state);
        if state.is_ok_and(goes_on) {
            return Err(Error::Busy("Another copy runs now. Pause it or wait."));
        }
    }
    Ok(())
}

/// Stop a copy and keep what it has.
///
/// # Errors
/// `NotReady`: the job does not copy now.
pub fn pause(setting: &Setting<'_>, id: Uuid) -> Result<()> {
    let _lock = setting.lock()?;
    let Open { row, record, .. } = open(setting, id)?;
    let runs = goes_on(row.state) && record.wanted;
    if !runs || record.phase != Phase::Copying {
        return Err(Error::NotReady);
    }
    // The unit writes its records at the same time, so this uses no temporary file beside them.
    std::fs::File::create(setting.pause(id))
        .map(drop)
        .map_err(Error::at_records)
}

/// Go on with an interrupted job, or with one that rests and does not wait for an approval.
///
/// # Errors
/// `NotReady`: the job is neither. `Busy`: another copy runs. `NoSpace`: the folder was full, and it
/// has no more room than then.
pub fn resume(setting: &Setting<'_>, id: Uuid) -> Result<()> {
    let _lock = setting.lock()?;
    let Open {
        row, mut record, ..
    } = open(setting, id)?;
    let rests = row.state == State::Waiting && record.phase != Phase::Ready;
    if stops(setting, &row) || !(rests || row.state == State::Interrupted) {
        return Err(Error::NotReady);
    }
    let was_full = record.error == Some(Problem::from(Error::FolderFull));
    if was_full && let Some(check) = &mut record.check {
        let free = setting.host.shelf(record.folder)?.free;
        if free.is_some_and(|free| check.free_bytes.is_some_and(|before| free <= before)) {
            return Err(Error::NoSpace);
        }
        (check.free_bytes, check.fits) = (free, None);
    }
    if matches!(record.phase, Phase::Copying | Phase::Placing) {
        require_no_other(setting, id)?;
    }
    let _short = setting.host.short_step()?;
    private::remove(&setting.pause(id))?;
    // The unit stopped before the journal knew that the job is ready. It only has to tell it.
    record.wanted = record.phase != Phase::Ready;
    if record.wanted {
        record.error = None;
    }
    setting.launch(id, || record.save(setting))
}

/// End a job and remove what it copied so far.
///
/// # Errors
/// `NotReady`: the job ended, or all its files have their names in the shared folder.
pub fn cancel(setting: &Setting<'_>, id: Uuid) -> Result<()> {
    let _lock = setting.lock()?;
    let Open {
        journal,
        mut record,
        ..
    } = open(setting, id)?;
    // The wish is work for the unit too.
    let was_starting = setting.is_starting(id);
    setting.expect_unit(id);
    match journal.request_cancel(id, now()) {
        Ok(row) if row.state == State::Cancelled => {}
        // The unit removes the files. It alone may write in the shared folder.
        Ok(_) => return setting.launch(id, || Ok(())),
        // The drive can be full of this very copy. The unit makes room before it writes.
        Err(anima_os_jobs::Error::Io(_)) => return cancel_by_file(setting, id),
        // The journal takes no wish while files get their names. The unit keeps those that have one.
        Err(anima_os_jobs::Error::NotAllowed(_))
            if matches!(record.phase, Phase::Copying | Phase::Placing) =>
        {
            return cancel_by_file(setting, id);
        }
        Err(error) => {
            if !was_starting {
                private::remove(&setting.launched(id))?;
            }
            return Err(journal_error(error));
        }
    }
    private::remove(&setting.secret(id))?;
    record.phase = Phase::Ending(Outcome::Cancelled);
    record.wanted = false;
    record.ended_at = Some(now());
    record.save(setting)
}

fn cancel_by_file(setting: &Setting<'_>, id: Uuid) -> Result<()> {
    setting.launch(id, || {
        std::fs::File::create(setting.cancel(id)).map_err(Error::at_records)?;
        // A full drive cannot keep it, and the cancel is what makes room there.
        let _ = private::mark(&setting.kept_cancel(id));
        Ok(())
    })
}
