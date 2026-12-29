//! The marks of the shelves (TH61) between the runner, which keeps them, and the hub, which shows
//! them on each other client and passes back a mark that the person made there (K8 Sections 4.1
//! and 8.2).

use std::collections::HashMap;

use agent_threads::control::{Action, Listing, ListingChange, Marks, Outcome, ThreadRow};
use daemon_core::wire::{AskedMarks, ThreadMarks, ThreadSummary};
use uuid::Uuid;

use super::{call, wakes};
use crate::config::home::Home;

/// The names that a thread can have in the listings: its own, which the desktop uses for a thread
/// that the runner drives, and its session, which names it in the list of the session files.
/// Claude Code has one ID for both.
fn names(row: &ThreadRow) -> impl Iterator<Item = Uuid> {
    let session = row.session.as_deref().and_then(|id| id.parse().ok());
    [Some(row.id), session.filter(|id| *id != row.id)]
        .into_iter()
        .flatten()
}

/// The newest marks of a thread under any of its names.
pub(super) fn newest(row: &ThreadRow, kept: &HashMap<Uuid, Marks>) -> Marks {
    names(row)
        .filter_map(|name| kept.get(&name).copied())
        .max_by_key(Marks::changed_at)
        .unwrap_or_default()
}

/// Puts the marks that the runner keeps on `rows`. Without an answer of the runner the rows carry
/// none, which leaves the marks of the hub as they are.
pub(super) async fn attach(home: &Home, threads: &[ThreadRow], rows: &mut [ThreadSummary]) {
    let Some(Outcome::Listings { listings }) = call(home, Action::Listings).await else {
        return;
    };
    let kept: HashMap<Uuid, Marks> = listings
        .into_iter()
        .map(|listing| (listing.thread, listing.marks))
        .collect();
    let held: HashMap<Uuid, Marks> = threads
        .iter()
        .map(|row| (row.id, newest(row, &kept)))
        .collect();
    for row in rows {
        let marks = held.get(&row.runner_id).copied().unwrap_or_default();
        row.marks = Some(sent(marks));
    }
}

/// Gives the runner the marks that the person made on another client. The hub asks again until a
/// summary carries them, so a failure here needs no retry.
pub(crate) async fn adopt(home: Home, asked: Vec<AskedMarks>) {
    let Some(Outcome::Threads { threads, .. }) = call(&home, Action::List).await else {
        return;
    };
    let Some(Outcome::Listings { listings }) = call(&home, Action::Listings).await else {
        return;
    };
    let mut taken = false;
    for (thread, marks) in newer(asked, &threads, &listings) {
        let change = ListingChange::Adopt { marks };
        if matches!(
            call(&home, Action::ChangeListing { thread, change }).await,
            Some(Outcome::Listings { .. })
        ) {
            taken = true;
        } else {
            tracing::warn!(%thread, "the runner did not take the marks of a thread");
        }
    }
    if taken {
        wakes::publication_requested();
    }
}

/// The marks of `asked` that the runner does not hold yet, for each name of their thread. The hub
/// repeats a mark in each answer, also one for a thread that this computer no longer has or
/// does not share, so such a mark must cost no publication.
pub(super) fn newer(
    asked: Vec<AskedMarks>,
    threads: &[ThreadRow],
    listings: &[Listing],
) -> Vec<(Uuid, Marks)> {
    let held = |name: Uuid| {
        let listing = listings.iter().find(|listing| listing.thread == name)?;
        listing.marks.changed_at()
    };
    asked
        .into_iter()
        .filter_map(|ask| {
            let row = threads.iter().find(|row| row.id == ask.runner_id)?;
            Some((row, received(ask.marks)))
        })
        .flat_map(|(row, marks)| names(row).map(move |name| (name, marks)))
        .filter(|(name, marks)| marks.changed_at() > held(*name))
        .collect()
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

const fn received(marks: ThreadMarks) -> Marks {
    Marks {
        settled_at: marks.settled_at,
        unsettled_at: marks.unsettled_at,
        snoozed_at: marks.snoozed_at,
        snoozed_until: marks.snoozed_until,
        woke_at: marks.woke_at,
    }
}
