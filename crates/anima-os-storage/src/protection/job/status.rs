//! What a person sees of the job.
use serde::Serialize;
use uuid::Uuid;

use super::super::{
    filesystem,
    record::{self, Failure, Kind, Operation, Phase},
    reports::{Balance, Replace},
};
use crate::Result;

#[derive(Serialize)]
struct Shown<'a> {
    schema: u8,
    operation: Option<Progress<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress<'a> {
    id: Uuid,
    kind: Kind,
    phase: Phase,
    /// How far this phase is, when it can tell.
    percent: Option<u8>,
    started_at: &'a str,
    ended_at: Option<&'a str>,
    error: Option<&'a Failure>,
    corrected: u64,
}

pub fn show() -> Result<()> {
    crate::require_root("Reading the drive job needs local root authority.")?;
    let operation = record::operation()?;
    let ended = operation
        .as_ref()
        .filter(|operation| operation.active())
        .and_then(record::kept_for_this_start);
    print(ended.as_ref().or(operation.as_ref()))
}

pub fn print(operation: Option<&Operation>) -> Result<()> {
    let shown = Shown {
        schema: 1,
        operation: operation.map(|operation| Progress {
            id: operation.id,
            kind: operation.kind,
            phase: operation.phase,
            percent: percent(operation),
            started_at: &operation.started_at,
            ended_at: operation.ended_at.as_deref(),
            error: operation.error.as_ref(),
            corrected: operation.corrected,
        }),
    };
    println!("{}", serde_json::to_string(&shown)?);
    Ok(())
}

fn percent(operation: &Operation) -> Option<u8> {
    if operation.phase == Phase::Done {
        return Some(100);
    }
    if !operation.active() {
        return None;
    }
    match operation.phase {
        Phase::Joining if operation.kind == Kind::Replace => match filesystem::replace().ok()? {
            Replace::Running(percent) => Some(percent),
            _ => None,
        },
        Phase::Balancing => match filesystem::balance().ok()? {
            Balance::Running(percent) => Some(percent),
            _ => None,
        },
        Phase::Checking => filesystem::scrub_progress(),
        _ => None,
    }
}
