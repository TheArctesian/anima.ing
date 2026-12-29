//! How often one run may call its tools (K10 Section 6.5 E): 60 calls in each minute. A list of the
//! tools counts too.

use std::{
    collections::{HashMap, VecDeque},
    sync::{Mutex, PoisonError},
};

use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

const CALLS: usize = 60;
const SPAN: TimeDelta = TimeDelta::minutes(1);

/// The times of the calls of the last minute, for each run that made one. Only a run
/// that the hub started for a workstream gets an entry, and it goes a minute after its last call.
#[derive(Debug, Default)]
pub(super) struct Pace(Mutex<HashMap<Uuid, VecDeque<DateTime<Utc>>>>);

impl Pace {
    /// Whether `run` may make a call at `now`, and if so counts it.
    pub(super) fn admit(&self, run: Uuid, now: DateTime<Utc>) -> bool {
        let mut calls = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        calls.retain(|_, times| {
            // A clock that went back starts the minute again.
            times.retain(|at| *at <= now && now - *at < SPAN);
            !times.is_empty()
        });
        let times = calls.entry(run).or_default();
        let admitted = times.len() < CALLS;
        if admitted {
            times.push_back(now);
        }
        admitted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k10_6_5_e_a_run_makes_60_calls_in_each_minute_and_no_run_spends_for_another() {
        let pace = Pace::default();
        let (run, other) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let start = DateTime::<Utc>::UNIX_EPOCH;
        let at = |seconds| start + TimeDelta::seconds(seconds);
        assert!((0..60).all(|second| pace.admit(run, at(second))));
        assert!(!pace.admit(run, at(59)));
        assert!(pace.admit(other, at(59)));
        assert!(pace.admit(run, at(60)), "the first call is a minute old");
        assert!(!pace.admit(run, at(60)), "the second call is not");
    }
}
