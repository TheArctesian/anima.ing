//! What one accepted batch said about the update of its machine, kept in the push transaction, and
//! the event of each new try (ROL-052).

use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use super::super::{
    Error,
    aim::try_text,
    model::{Cause, Outcome, Try},
    store::{self, Arrival},
};
use super::update_check::{CheckNote, reported};
use crate::{
    fleet::events::{self, ActorKind, Bus, NewEvent, Severity},
    ids::DeviceId,
};

/// Keeps what the batch taken at `now` said; writes one event when its newest try is new. The
/// note is for the update check of the machine, after the push committed ([`super::follow`]).
///
/// # Errors
///
/// The database failed.
pub async fn record_batch(
    conn: &mut PgConnection,
    (bus, now): (&Bus, DateTime<Utc>),
    (device, name): (DeviceId, &str),
    arrival: Arrival<'_>,
) -> Result<CheckNote, Error> {
    let mut note = CheckNote {
        device,
        updates_itself: arrival.update.is_some(),
        report: None,
    };
    let before = store::record(&mut *conn, device, arrival, now).await?;
    let Some(after) = store::machine_in(&mut *conn, device).await? else {
        return Ok(note);
    };
    let last_before = before
        .and_then(|recorded| recorded.said)
        .and_then(|said| said.last);
    let last = after.said.and_then(|said| said.last);
    note.report = reported(last_before, last);
    if let Some(tried) = last.filter(|_| try_text(last) != try_text(last_before)) {
        events::record(conn, bus, now, event(device, name, tried)).await?;
    }
    Ok(note)
}

fn cause_words(cause: Cause) -> &'static str {
    match cause {
        Cause::RecordSignature => "the signature of the release record is not good",
        Cause::RecordMismatch => "the release record names a different release",
        Cause::FileMismatch => "the program file is not the one of the record",
        Cause::LowerVersion => "the version is lower than the installed one",
        Cause::NotReplaceable => "the release cannot replace the installed version",
        Cause::FetchFailed => "the release did not arrive whole",
        Cause::NoSpace => "the machine has no space for it",
        Cause::StartFailed => "the new version did not start",
        Cause::NoCheck => "the new version passed no check in 3 minutes",
        Cause::Asked => "the hub asked for the previous version",
        Cause::Failed => "it failed",
    }
}

/// The event of one try: installed is information, a refusal a warning, a rollback an error.
fn event(device: DeviceId, name: &str, tried: Try) -> NewEvent {
    let version = tried.version;
    let (severity, message) = match tried.outcome {
        Outcome::Installed => (
            Severity::Info,
            format!("The daemon on {name} updated to {version}."),
        ),
        Outcome::Refused(cause) => (
            Severity::Warning,
            format!(
                "The daemon on {name} refused {version}: {}.",
                cause_words(cause)
            ),
        ),
        Outcome::RolledBack(Cause::Asked) => (
            Severity::Info,
            format!("The daemon on {name} rolled back from {version}, as the hub asked."),
        ),
        Outcome::RolledBack(cause) => (
            Severity::Error,
            format!(
                "The daemon on {name} rolled back from {version}: {}.",
                cause_words(cause)
            ),
        ),
    };
    NewEvent {
        severity,
        source: events::Source::Device,
        device: Some((device, name.to_owned())),
        message,
        actor: ActorKind::Hub,
    }
}
