//! Tries of a Keychain call that waited (R-322): quick at first, so a person who allows the
//! daemon sees it work soon, then slow, so a computer with nobody at it is not busy.

use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};

const QUICK_TRIES: u32 = 20;
const QUICK: Duration = Duration::from_secs(30);
const SLOW: Duration = Duration::from_mins(5);

#[must_use]
pub const fn next_try(waited: u32) -> Duration {
    if waited < QUICK_TRIES { QUICK } else { SLOW }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tries {
    waited: u32,
    next_at: DateTime<Utc>,
}

impl Tries {
    #[must_use]
    pub fn first(now: DateTime<Utc>) -> Self {
        Self {
            waited: 1,
            next_at: now + pause(0),
        }
    }

    #[must_use]
    pub fn again(self, now: DateTime<Utc>) -> Self {
        Self {
            waited: self.waited.saturating_add(1),
            next_at: now + pause(self.waited),
        }
    }

    #[must_use]
    pub fn due(&self, now: DateTime<Utc>) -> bool {
        now >= self.next_at
    }
}

fn pause(waited: u32) -> TimeDelta {
    TimeDelta::from_std(next_try(waited)).unwrap_or(TimeDelta::minutes(5))
}
