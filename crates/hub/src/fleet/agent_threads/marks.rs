//! The marks of the shelves of a thread (TH61): settled, taken back, snoozed or woken. The device
//! of the thread keeps them. A mark that a person makes on another client is stored here at once,
//! so that each client shows it, and is passed to the device until its summary carries it (K8
//! Sections 4.1 and 8.2). The newest change wins.

use agent_threads::control::{Listing, ListingChange, Marks};
use chrono::{DateTime, SubsecRound as _, TimeDelta, Utc};
use daemon_core::wire::{AskedMarks, ThreadMarks};
use sqlx::PgPool;
use uuid::Uuid;

use super::{model::Summary, store};
use crate::ids::DeviceId;

/// How long a mark waits for a device that does not take it: an old daemon, or a thread that the
/// device no longer has.
const WAITS: TimeDelta = TimeDelta::days(30);

pub(super) enum Refused {
    UnknownThread,
    /// The end of a snooze is past or too far.
    SnoozeTime,
    Database(sqlx::Error),
}

impl From<sqlx::Error> for Refused {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

/// Makes `change` on the thread `id` at `now`, and gives its summary.
pub(super) async fn change(
    pool: &PgPool,
    id: Uuid,
    change: &ListingChange,
    now: DateTime<Utc>,
) -> Result<Summary, Refused> {
    let mut tx = pool.begin().await?;
    let (held, prompted) = store::marks::held(&mut tx, id)
        .await?
        .ok_or(Refused::UnknownThread)?;
    let held = kept(held);
    let at = moment(&held, prompted, now);
    let listing = Listing {
        marks: held,
        ..Listing::default()
    };
    let marks = listing
        .changed(change, at)
        .map_err(|_| Refused::SnoozeTime)?
        .marks;
    // To wake a thread that is not snoozed changes nothing, so nothing waits for the device.
    if marks.changed_at() == Some(at) {
        store::marks::ask(&mut tx, id, sent(marks), at).await?;
    }
    let summary = store::summary(&mut tx, id)
        .await?
        .ok_or(Refused::UnknownThread)?;
    tx.commit().await?;
    Ok(summary)
}

/// The time of a change made now, in the precision of the store. It is after the last mark and
/// not before the last prompt, so a device whose clock runs ahead cannot undo the change.
fn moment(held: &Marks, prompted: Option<DateTime<Utc>>, now: DateTime<Utc>) -> DateTime<Utc> {
    let after = held.changed_at().map(|at| at + TimeDelta::microseconds(1));
    [after, prompted]
        .into_iter()
        .flatten()
        .fold(now, DateTime::max)
        .trunc_subsecs(6)
}

/// A mark asked at this time or before it waits no more at `now`: the device is not asked again,
/// and its own marks count.
pub(super) fn waits_since(now: DateTime<Utc>) -> DateTime<Utc> {
    now - WAITS
}

/// The marks that `device` does not hold yet; `None` when it holds each.
pub(in crate::fleet) async fn asked(
    pool: &PgPool,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<Option<Vec<AskedMarks>>, sqlx::Error> {
    let asked = store::marks::asked(pool, device, waits_since(now)).await?;
    Ok((!asked.is_empty()).then_some(asked))
}

const fn sent(marks: Marks) -> ThreadMarks {
    ThreadMarks {
        settled_at: marks.settled_at,
        unsettled_at: marks.unsettled_at,
        snoozed_at: marks.snoozed_at,
        snoozed_until: marks.snoozed_until,
        woke_at: marks.woke_at,
    }
}

pub(super) const fn kept(marks: ThreadMarks) -> Marks {
    Marks {
        settled_at: marks.settled_at,
        unsettled_at: marks.unsettled_at,
        snoozed_at: marks.snoozed_at,
        snoozed_until: marks.snoozed_until,
        woke_at: marks.woke_at,
    }
}
