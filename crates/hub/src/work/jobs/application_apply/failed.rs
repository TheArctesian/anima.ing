//! The notice of a failed install or update (HOST-036, NOT-001; R-NEW-h20work): the application,
//! the machine and the reason code, never a line of the log (CR-14, LOG-007).

use chrono::{DateTime, Utc};
use daemon_core::wire::{ApplicationApply, WorkType};
use sqlx::PgConnection;

use super::super::{Error, Job, State, store::history};
use crate::fleet::notifications::{self, ApplicationFailed};

/// Queues the notice when `job` is an apply that ended failed; any other job is left alone.
///
/// # Errors
/// `Database`, `Unreadable`, or `Notice` when the outbox cannot take the rows.
pub(in crate::work::jobs) async fn notify(
    conn: &mut PgConnection,
    job: &Job,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    if job.asked.work_type != WorkType::ApplicationApply || job.state != State::Failed {
        return Ok(());
    }
    let device = job.asked.machine.ok_or(Error::Unreadable)?;
    let parameters: ApplicationApply =
        serde_json::from_value(job.asked.parameters.clone()).map_err(|_| Error::Unreadable)?;
    let notice = ApplicationFailed {
        application: super::watch::project(parameters.application),
        machine: history::machine_name(conn, device).await?,
        update: history::applied_before(conn, job).await?,
        reason: job.reason.clone(),
    };
    notifications::queue_application_failed(conn, (&notice, now))
        .await
        .map_err(|error| Error::Notice(Box::new(error)))?;
    Ok(())
}
