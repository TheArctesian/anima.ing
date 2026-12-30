//! Which copies are no longer needed: for each thing, the newest of 7 days, 4 weeks and 6 months
//! stay, and also the last 3 that a person asked for, each one marked to keep, and all of the last
//! 30 days. The last rule means that false copies cannot push out good ones quickly.
//!
//! Complete copies and the incomplete ones that are newer than all of them have their own days,
//! weeks and months. So the newest copy and the newest complete one always stay, and an incomplete
//! copy never pushes out a complete one.
use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Datelike as _, NaiveDate, TimeDelta, Utc};
use chrono_tz::Tz;

use super::super::browse::{has, thing_of};
use crate::{
    restic::{Mark, StoredCopy},
    thing::{CopyId, Thing},
};

const GUARD: TimeDelta = TimeDelta::days(30);
const ASKED: usize = 3;
/// The name of the period that a day belongs to.
type Period = fn(NaiveDate) -> (i32, u32);
const PERIODS: [(usize, Period); 3] = [
    (7, |day| (day.year(), day.ordinal())),
    (4, |day| (day.iso_week().year(), day.iso_week().week())),
    (6, |day| (day.year(), day.month())),
];

/// A copy with no known thing is not ours, so it is never in the answer.
pub(super) fn outdated(copies: &[StoredCopy], now: DateTime<Utc>, zone: Tz) -> Vec<CopyId> {
    let mut things: BTreeMap<Thing, Vec<&StoredCopy>> = BTreeMap::new();
    for copy in copies {
        if let Some(thing) = thing_of(copy) {
            things.entry(thing).or_default().push(copy);
        }
    }
    things
        .into_values()
        .flat_map(|copies| outdated_of(copies, now, zone))
        .collect()
}

fn outdated_of(mut copies: Vec<&StoredCopy>, now: DateTime<Utc>, zone: Tz) -> Vec<CopyId> {
    copies.sort_by_key(|copy| std::cmp::Reverse(copy.at));
    let mut kept: BTreeSet<usize> = BTreeSet::new();
    for (index, copy) in copies.iter().enumerate() {
        // A copy from the future has a wrong date, so its age is not known.
        if now.signed_duration_since(copy.at) <= GUARD || has(copy, Mark::Keep) {
            kept.insert(index);
        }
    }
    let newest_complete = copies.iter().position(|copy| has(copy, Mark::Complete));
    let (newer, rest) = copies.split_at(newest_complete.unwrap_or(copies.len()));
    let complete = (newer.len()..).zip(rest);
    let complete = complete.filter(|(_, copy)| has(copy, Mark::Complete));
    let newer: Vec<_> = (0..).zip(newer).collect();
    for group in [newer, complete.collect()] {
        let asked = group.iter().filter(|(_, copy)| has(copy, Mark::Asked));
        kept.extend(asked.take(ASKED).map(|(index, _)| index));
        for (count, period) in PERIODS {
            let mut seen = BTreeSet::new();
            for (index, copy) in &group {
                let day = copy.at.with_timezone(&zone).date_naive();
                if seen.len() < count && seen.insert(period(day)) {
                    kept.insert(*index);
                }
            }
        }
    }
    let old = copies.iter().enumerate();
    old.filter(|(index, _)| !kept.contains(index))
        .map(|(_, copy)| copy.copy.clone())
        .collect()
}

#[cfg(test)]
mod tests;
