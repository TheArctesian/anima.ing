//! The update check of each machine whose daemon updates itself (R-908 item 1; ROL-031, ROL-050):
//! the checks domain holds it, and the rollout reports to it. A batch keeps it and reports a new
//! try; a rollout that stops at the machine reports Down, and a continue past it reports Up.

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::super::{
    Error,
    aim::try_text,
    model::{Cause, Outcome, Try},
};
use crate::{
    fleet::{
        checks::{self, OwnReport},
        events::Bus,
    },
    ids::DeviceId,
};

/// Why the update check is Down after a rollback of the daemon.
const ROLLED_BACK: &str = "The daemon rolled back its update.";
/// Why the update check is Down after a rollout stopped at the machine.
const STOPPED: &str = "A rollout stopped at this machine.";

/// What one accepted batch asks of the update check of its machine, after the push committed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckNote {
    pub device: DeviceId,
    /// The batch had an `update` member: only a daemon that can update itself sends one (K8
    /// Section 4, `daemonBuild.updater` `unit`).
    pub updates_itself: bool,
    pub report: Option<OwnReport>,
}

/// The report of a new try: Up when it installed, Down when the daemon rolled back by itself.
/// An asked rollback and a refusal report nothing; a rollout that stops at the machine reports.
#[must_use]
pub fn reported(before: Option<Try>, after: Option<Try>) -> Option<OwnReport> {
    let tried = after.filter(|_| try_text(after) != try_text(before))?;
    match tried.outcome {
        Outcome::Installed => Some(OwnReport::Up),
        Outcome::RolledBack(Cause::Asked) | Outcome::Refused(_) => None,
        Outcome::RolledBack(_) => Some(OwnReport::Down(ROLLED_BACK)),
    }
}

/// Keeps the update check of the machine of `note` and gives it the report of the batch.
///
/// # Errors
///
/// The checks domain failed.
pub async fn follow(
    (db, bus): (&PgPool, &Bus),
    note: CheckNote,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    checks::keep_update_check(db, note.device, note.updates_itself)
        .await
        .map_err(Error::Checks)?;
    match note.report {
        Some(report) => tell((db, bus), note.device, report, now).await,
        None => Ok(()),
    }
}

/// A rollout stopped at `device`: its update check goes Down.
///
/// # Errors
///
/// The checks domain failed.
pub async fn stopped_at(
    (db, bus): (&PgPool, &Bus),
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    tell((db, bus), device, OwnReport::Down(STOPPED), now).await
}

/// The operator continued past `device`: its update check goes Up.
///
/// # Errors
///
/// The checks domain failed.
pub async fn continued(
    (db, bus): (&PgPool, &Bus),
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    tell((db, bus), device, OwnReport::Up, now).await
}

async fn tell(
    (db, bus): (&PgPool, &Bus),
    device: DeviceId,
    report: OwnReport,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    checks::report_update_check((db, bus), device, report, now)
        .await
        .map_err(Error::Checks)
}
