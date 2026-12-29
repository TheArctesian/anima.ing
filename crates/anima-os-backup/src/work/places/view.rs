//! A place as a person sees it. This reads only the records and never the drive.
use std::collections::BTreeSet;

use chrono::{DateTime, Utc};

use super::super::{Backup, config::Chosen};
use crate::{
    answer::{
        Access, Cleanup, CleanupState, HeldBy, KeyState, Place, PlaceDrive, PlaceKind, PlaceState,
        RecoveryKey, Test, TestState,
    },
    schedule::Clock,
    state::{AtPlace, State},
};

const DAY: i64 = 24 * 3600;
pub(in crate::work) const MONTH: i64 = 30 * DAY;
const YEAR: i64 = 365 * DAY;

impl Backup<'_> {
    pub(in crate::work) fn view(&self, place: &Chosen, state: &State) -> Place {
        let known = state.at(place.id, (self.clock)());
        let on = place.copies_are_on();
        let test = known.test.as_ref();
        Place {
            id: place.id,
            name: place.name.clone(),
            kind: PlaceKind::UsbDrive,
            state: self.place_state(place, &known),
            access: place.access,
            drive: PlaceDrive {
                file_system: place.file_system.clone(),
                model: place.model.clone(),
                size_bytes: place.size_bytes,
                free_bytes: known.free_bytes,
                seen_at: known.seen.map(|at| at.timestamp()),
            },
            recovery_key: recovery_key(place, &known, self.now()),
            added_at: place.added_at,
            last_copy_at: newest(&known).map(|at| at.timestamp()),
            test: Test {
                state: test.map_or(TestState::Waiting, |test| test.result),
                at: test.and_then(|test| test.at).map(|at| at.timestamp()),
                next_at: next_test(&known).filter(|_| on),
                things: test.map_or_else(Vec::new, |test| test.things.clone()),
            },
            cleanup: cleanup(place, &known, (self.clock)()),
            server_can_erase: true,
        }
    }

    fn place_state(&self, place: &Chosen, known: &AtPlace) -> PlaceState {
        let key_is_gone =
            place.access == Access::ReadOnly && !self.paths.typed_key(place.id).exists();
        if place.key_checked_at.is_none() {
            PlaceState::NeedsKey
        } else if !self.host.present(&place.file_system) {
            PlaceState::Away
        } else if known.trouble.is_some() || key_is_gone || key_is_changed(place, known) {
            PlaceState::NeedsPerson
        } else {
            PlaceState::Ready
        }
    }
}

/// The key that the person typed back no longer opens the copies.
pub(in crate::work) fn key_is_changed(place: &Chosen, known: &AtPlace) -> bool {
    place.key_checked_at.is_some() && !known.has_key(place.key_checked.as_ref())
}

fn recovery_key(place: &Chosen, known: &AtPlace, now: i64) -> RecoveryKey {
    let changed = key_is_changed(place, known);
    let none_left = changed && known.keys.as_ref().is_some_and(BTreeSet::is_empty);
    let made_at = place.key_made_at.filter(|_| !none_left);
    let checked_at = place.key_checked_at.filter(|_| !changed);
    let pending = place.key_pending.as_ref();
    let state = match (made_at, checked_at) {
        (_, Some(at)) if now - at > YEAR => KeyState::AskAgain,
        (_, Some(_)) => KeyState::Checked,
        (Some(_), None) => KeyState::NotChecked,
        (None, None) => KeyState::Missing,
    };
    RecoveryKey {
        state,
        checked_at,
        pending: checked_at.is_some() && pending.is_some() && known.has_key(pending),
    }
}

pub(in crate::work) fn cleanup(place: &Chosen, known: &AtPlace, clock: Clock) -> Cleanup {
    let reason = held_by(known, clock);
    // A cleanup that failed waits a day.
    let again = known.clean_tried.map(|at| at.timestamp() + DAY);
    Cleanup {
        state: if reason.is_some() {
            CleanupState::Held
        } else {
            CleanupState::Scheduled
        },
        reason,
        last_at: known.cleaned.map(|at| at.timestamp()),
        next_at: cleanup_due(place, known, clock)
            .map(|due| again.map_or(due, |again| due.max(again))),
    }
}

/// From when a person can start a cleanup. The first one is a month after the place was added.
pub(in crate::work) fn cleanup_due(place: &Chosen, known: &AtPlace, clock: Clock) -> Option<i64> {
    let last = known.cleaned.map_or(place.added_at, |at| at.timestamp());
    let last = known.misdated.map_or(last, |at| last.max(at.timestamp()));
    (place.copies_are_on() && held_by(known, clock).is_none()).then_some(last + MONTH)
}

fn held_by(known: &AtPlace, clock: Clock) -> Option<HeldBy> {
    if known.held {
        Some(HeldBy::ChangedALot)
    } else if known.test_failed {
        Some(HeldBy::TestFailed)
    } else {
        (!clock.set).then_some(HeldBy::ClockNotSet)
    }
}

fn newest(known: &AtPlace) -> Option<DateTime<Utc>> {
    known.things.values().filter_map(|thing| thing.copied).max()
}

/// A month after the last test. Without one, or when its time is not known, the test waits for a
/// complete copy only.
pub(in crate::work) fn next_test(known: &AtPlace) -> Option<i64> {
    match known.test.as_ref().and_then(|test| test.at) {
        Some(at) => Some(at.timestamp() + MONTH),
        None => newest(known).map(|at| at.timestamp()),
    }
}
