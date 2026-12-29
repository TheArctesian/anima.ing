//! A place as a person sees it. This reads only the records and never the drive.
use chrono::{DateTime, Utc};

use super::super::{Backup, config::Chosen};
use crate::{
    answer::{
        Access, Cleanup, CleanupState, HeldBy, KeyState, Place, PlaceDrive, PlaceKind, PlaceState,
        RecoveryKey, Test, TestState,
    },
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
            recovery_key: recovery_key(place, self.now()),
            added_at: place.added_at,
            last_copy_at: newest(&known).map(|at| at.timestamp()),
            test: Test {
                state: test.map_or(TestState::Waiting, |test| test.result),
                at: test.and_then(|test| test.at).map(|at| at.timestamp()),
                next_at: next_test(&known).filter(|_| on),
                things: test.map_or_else(Vec::new, |test| test.things.clone()),
            },
            cleanup: cleanup(place, &known),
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
        } else if known.trouble.is_some() || key_is_gone {
            PlaceState::NeedsPerson
        } else {
            PlaceState::Ready
        }
    }
}

fn recovery_key(place: &Chosen, now: i64) -> RecoveryKey {
    let state = match (place.key_made_at, place.key_checked_at) {
        (_, Some(at)) if now - at > YEAR => KeyState::AskAgain,
        (_, Some(_)) => KeyState::Checked,
        (Some(_), None) => KeyState::NotChecked,
        (None, None) => KeyState::Missing,
    };
    RecoveryKey {
        state,
        checked_at: place.key_checked_at,
        pending: place.key_pending.is_some() && place.key_checked_at.is_some(),
    }
}

pub(in crate::work) fn cleanup(place: &Chosen, known: &AtPlace) -> Cleanup {
    let reason = held_by(known);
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
        next_at: cleanup_due(place, known).map(|due| again.map_or(due, |again| due.max(again))),
    }
}

/// From when a person can start a cleanup. The first one is a month after the place was added.
pub(in crate::work) fn cleanup_due(place: &Chosen, known: &AtPlace) -> Option<i64> {
    let last = known.cleaned.map_or(place.added_at, |at| at.timestamp());
    (place.copies_are_on() && held_by(known).is_none()).then_some(last + MONTH)
}

fn held_by(known: &AtPlace) -> Option<HeldBy> {
    if known.held {
        Some(HeldBy::ChangedALot)
    } else {
        known.test_failed.then_some(HeldBy::TestFailed)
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
