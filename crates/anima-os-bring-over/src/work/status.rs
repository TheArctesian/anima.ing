//! The jobs as the console shows them. It changes nothing.
use anima_os_jobs::{Record as Row, Row as Listed, Source, State};
use rustix::process::geteuid;
use serde::Serialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Check, OWNER, Phase, Problem, Record, Setting, name};
use crate::{Error, Result, engine::Amount, path::SourcePath, private};

const SHOWN: usize = 100;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Job<'a> {
    id: Uuid,
    state: &'static str,
    from: Value,
    folder: Uuid,
    items: Vec<&'a str>,
    /// The parts that the person left out, the first ones.
    skipped: Vec<&'a str>,
    check: Option<&'a Check>,
    done: Option<Amount>,
    error: Option<&'a Problem>,
    created_at: u64,
    ended_at: Option<u64>,
}

/// What the journal says about a job now. Work without a worker is interrupted.
pub(super) fn row(setting: &Setting<'_>, id: Uuid) -> Result<Row> {
    let mut all = rows(setting)?.0.into_iter();
    all.find(|row| row.id == id)
        .ok_or(Error::NotFound("There is no such copy."))
}

/// The rows that can be read, and the number of the others.
fn rows(setting: &Setting<'_>) -> Result<(Vec<Row>, usize)> {
    let source = Source {
        owner: name(OWNER)?,
        uid: geteuid().as_raw(),
    };
    let (mut rows, mut unreadable) = (Vec::new(), 0);
    for row in anima_os_jobs::read(&setting.jobs, &[source]) {
        match row {
            Listed::Job(job) => rows.push(job.record),
            Listed::Unreadable(_) => unreadable += 1,
        }
    }
    Ok((rows, unreadable))
}

/// # Errors
/// The records cannot be listed.
pub fn status(setting: &Setting<'_>) -> Result<Value> {
    let (rows, damaged_rows) = rows(setting)?;
    let (records, _) = Record::all(setting)?;
    // Home lists these too, so a person must not see an empty page here.
    let has_record = |row: &&Row| records.iter().any(|record| record.id == row.id);
    let without_record = rows.iter().filter(|row| row.active() && !has_record(row));
    let unreadable = damaged_rows + without_record.count();
    let shown = records.iter().filter(|record| !record.dismissed);
    let jobs: Vec<_> = shown
        .filter_map(|record| {
            let row = rows.iter().find(|row| row.id == record.id)?;
            Some(job(setting, record, row))
        })
        .collect();
    Ok(json!({ "jobs": jobs, "unreadable": unreadable }))
}

fn job<'a>(setting: &Setting<'_>, record: &'a Record, row: &Row) -> Job<'a> {
    let state = state(record, row);
    let live = (state == "copying").then(|| private::read(&setting.progress(record.id)));
    let live = live.and_then(Result::ok).flatten();
    let check = record.check.as_ref();
    let skipped = record.picks.iter().flat_map(|pick| &pick.skip);
    Job {
        id: record.id,
        state,
        from: json!({ "kind": record.from.kind(), "name": record.from.name() }),
        folder: record.folder,
        items: record.picks.iter().map(|pick| pick.path.as_str()).collect(),
        skipped: skipped.map(SourcePath::as_str).take(SHOWN).collect(),
        check,
        done: live.or(record.done),
        error: record.error.as_ref(),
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
        State::Waiting if record.phase == Phase::Copying && !record.wanted => "paused",
        State::Queued | State::Running | State::Waiting => match record.phase {
            Phase::Checking => "checking",
            Phase::Ready => "ready",
            Phase::Copying | Phase::Placing | Phase::Ending(_) => "copying",
        },
    }
}
