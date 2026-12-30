//! The jobs as the console shows them. It changes nothing, but removes what a killed `start` left.
use anima_os_jobs::{Record as Row, Row as Listed, Source, State};
use rustix::process::geteuid;
use serde::Serialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    Changed, Check, OWNER, Phase, Problem, Record, Setting, desk::stops, name,
    recover::remove_unborn,
};
use crate::{
    Error, Result,
    engine::{Amount, survey::LeftOut},
    path::SourcePath,
    private,
};

const SHOWN: usize = 100;
/// The session reads at most 1 MiB. The lists of all jobs together stay below this.
const LISTS: usize = 700_000;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Job<'a> {
    id: Uuid,
    state: &'static str,
    from: Value,
    folder: Uuid,
    items: Vec<&'a str>,
    /// The parts that the person left out.
    skipped: Vec<&'a str>,
    /// The items that have their name in the shared folder while the rest does not.
    placed: Vec<&'a str>,
    check: Option<Looked<'a>>,
    changed: Option<Changed>,
    done: Option<Amount>,
    error: Option<&'a Problem>,
    /// A person cancelled it, and the unit did not end it yet.
    cancelling: bool,
    /// A list here is not complete: it was too long to show.
    cut: bool,
    created_at: u64,
    ended_at: Option<u64>,
}

/// The check without what only the program needs.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Looked<'a> {
    files: u64,
    bytes: u64,
    free_bytes: Option<u64>,
    fits: Option<bool>,
    left: Vec<&'a LeftOut>,
    left_count: u64,
    warnings: Vec<Warning<'a>>,
}

/// What a person should know before the approval.
#[derive(Serialize)]
#[serde(tag = "code", rename_all = "snake_case")]
enum Warning<'a> {
    /// The drive was pulled out or lost its power, so its newest files can be missing.
    NotClosedWell,
    /// A part to leave out has no such name any more. Under another name it would come.
    PartNotFound { path: &'a SourcePath },
}

fn warnings(check: &Check) -> impl Iterator<Item = Warning<'_>> {
    let unclean = check.unclean.then_some(Warning::NotClosedWell);
    let missing = check.missing.iter();
    unclean
        .into_iter()
        .chain(missing.map(|path| Warning::PartNotFound { path }))
}

/// The bytes that the lists of one job may still take.
struct Room {
    left: usize,
    cut: bool,
}

impl Room {
    /// The first entries that fit into a part of the room.
    fn take<T: Serialize>(&mut self, parts: usize, all: impl IntoIterator<Item = T>) -> Vec<T> {
        let mut share = self.left / parts;
        let mut shown = Vec::new();
        for entry in all {
            let size = serde_json::to_string(&entry).map_or(usize::MAX, |text| text.len() + 1);
            if shown.len() == SHOWN || size > share {
                self.cut = true;
                break;
            }
            share -= size;
            self.left -= size;
            shown.push(entry);
        }
        shown
    }
}

/// What a job does now: it is `Running`, `Queued` while its unit comes or goes, `Waiting` when it
/// rests, `Interrupted` when it has work and no unit, or it ended.
pub(super) fn row(setting: &Setting<'_>, id: Uuid) -> Result<Row> {
    let mut all = Look::new(setting)?.rows.into_iter();
    all.find(|row| row.id == id)
        .ok_or(Error::NotFound("There is no such copy."))
}

/// The jobs that can be read, and the number of the rows that cannot.
struct Look {
    rows: Vec<Row>,
    records: Vec<Record>,
    damaged: usize,
}

impl Look {
    fn new(setting: &Setting<'_>) -> Result<Self> {
        let source = Source {
            owner: name(OWNER)?,
            uid: geteuid().as_raw(),
        };
        // A unit can go after this, and another one can come before the end. Both count.
        let ids = Record::all(setting)?.0.into_iter().map(|record| record.id);
        let units: Vec<_> = ids.filter(|id| setting.has_unit(*id)).collect();
        let (records, _) = Record::all(setting)?;
        let (mut rows, mut damaged) = (Vec::new(), 0);
        for row in anima_os_jobs::read(&setting.jobs, &[source]) {
            match row {
                Listed::Job(job) => rows.push(job.record),
                Listed::Unreadable(_) => damaged += 1,
            }
        }
        for row in &mut rows {
            let record = records.iter().find(|record| record.id == row.id);
            if record.is_some_and(|record| needs_unit(setting, record, row)) {
                let has_unit = units.contains(&row.id) || setting.has_unit(row.id);
                row.state = if has_unit {
                    State::Queued
                } else {
                    State::Interrupted
                };
            }
        }
        Ok(Self {
            rows,
            records,
            damaged,
        })
    }
}

/// Whether there is work for a unit, and no worker has it.
fn needs_unit(setting: &Setting<'_>, record: &Record, row: &Row) -> bool {
    match row.state {
        State::Queued | State::Interrupted => true,
        State::Waiting => record.wanted || stops(setting, row),
        State::Running | State::Succeeded | State::Failed | State::Cancelled => false,
    }
}

/// # Errors
/// The records cannot be listed.
pub fn status(setting: &Setting<'_>) -> Result<Value> {
    let Look {
        rows,
        records,
        damaged,
    } = Look::new(setting)?;
    let no_row = |record: &Record| rows.iter().all(|row| row.id != record.id);
    if records
        .iter()
        .any(|record| record.is_new() && no_row(record))
    {
        // A `start` that runs now has the lock. A trouble here must not hide the other jobs.
        let _ = setting.try_lock("lock").and_then(|lock| {
            lock.map_or(Ok(()), |_held| remove_unborn(setting, &setting.journal()?))
        });
    }
    // Home lists these too, so a person must not see an empty page here.
    let has_record = |row: &&Row| records.iter().any(|record| record.id == row.id);
    let without_record = rows.iter().filter(|row| row.active() && !has_record(row));
    let unreadable = damaged + without_record.count();
    let shown = records.iter().filter(|record| !record.dismissed);
    let shown: Vec<_> = shown
        .filter_map(|record| {
            let row = rows.iter().find(|row| row.id == record.id)?;
            Some((record, row))
        })
        .collect();
    let room = LISTS / shown.len().max(1);
    let jobs = shown
        .iter()
        .map(|(record, row)| job(setting, (record, row), room));
    let jobs: Vec<_> = jobs.collect();
    Ok(json!({ "jobs": jobs, "unreadable": unreadable }))
}

fn job<'a>(setting: &Setting<'_>, (record, row): (&'a Record, &Row), room: usize) -> Job<'a> {
    let state = state(record, row);
    let live = (state == "copying").then(|| private::read(&setting.progress(record.id)));
    let live = live.and_then(Result::ok).flatten();
    let mut room = Room {
        left: room,
        cut: false,
    };
    let picks = record.picks.iter();
    let skipped = record.picks.iter().flat_map(|pick| &pick.skip);
    let check = record.check.as_ref().map(|check| Looked {
        files: check.files,
        bytes: check.bytes,
        free_bytes: check.free_bytes,
        fits: check.fits,
        warnings: room.take(5, warnings(check)),
        left: room.take(2, &check.left),
        left_count: check.left_count,
    });
    let all_left = |check: &Looked<'_>| check.left.len() as u64 == check.left_count;
    Job {
        id: record.id,
        state,
        from: json!({ "kind": record.from.kind(), "name": record.from.name() }),
        folder: record.folder,
        items: room.take(3, picks.map(|pick| pick.path.as_str())),
        placed: room.take(2, record.placed.iter().map(SourcePath::as_str)),
        skipped: room.take(1, skipped.map(SourcePath::as_str)),
        cut: room.cut || !check.as_ref().is_none_or(all_left),
        check,
        changed: record.changed,
        done: live.or(record.done),
        error: record.error.as_ref(),
        cancelling: stops(setting, row),
        created_at: record.created_at,
        ended_at: record.ended_at,
    }
}

fn state(record: &Record, row: &Row) -> &'static str {
    match row.state {
        State::Succeeded => "done",
        State::Failed => "failed",
        State::Cancelled => "cancelled",
        State::Interrupted => "interrupted",
        // Only a job that rests takes an approval.
        State::Waiting if record.phase == Phase::Ready => "ready",
        State::Waiting => "paused",
        State::Queued | State::Running => match record.phase {
            Phase::Checking | Phase::Ready => "checking",
            Phase::Copying | Phase::Placing | Phase::Ending(_) => "copying",
        },
    }
}
