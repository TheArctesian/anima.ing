//! Evaluates one immutable, exact-generation evidence window without authorizing delivery.

use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

#[cfg(test)]
mod tests;

const WINDOW_GRACE: TimeDelta = TimeDelta::seconds(20);
const DECISION_AGE: TimeDelta = TimeDelta::minutes(2);
const MINUTE: TimeDelta = TimeDelta::minutes(1);
const UNITS_PER_MINUTE: i64 = 6 * 100;
const COMPLETE_SLOTS: u8 = 18;

pub(super) struct Window {
    pub(super) generation: Uuid,
    pub(super) ends_at: DateTime<Utc>,
    pub(super) minute_sums: [Option<i64>; 3],
    pub(super) observed_slots: u8,
}

#[derive(Clone, Copy)]
pub(super) struct Mute {
    pub(super) epoch: Uuid,
    pub(super) until: DateTime<Utc>,
    pub(super) pending: bool,
}

pub(super) struct Rule {
    pub(super) source: Uuid,
    pub(super) minimum: u16,
    pub(super) last_window_end: Option<DateTime<Utc>>,
    pub(super) last_decided_at: Option<DateTime<Utc>>,
    pub(super) active_incident: Option<Uuid>,
    pub(super) mute: Option<Mute>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Evidence {
    Unknown,
    Mixed,
    Above,
    Below,
}

impl Evidence {
    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Mixed => "mixed",
            Self::Above => "above",
            Self::Below => "below",
        }
    }

    fn of(window: &Window, minimum: u16) -> Self {
        if window.observed_slots != COMPLETE_SLOTS {
            return Self::Unknown;
        }
        let [Some(first), Some(second), Some(third)] = window.minute_sums else {
            return Self::Unknown;
        };
        let limit = i64::from(minimum) * UNITS_PER_MINUTE;
        let above = [first, second, third].map(|value| value >= limit);
        match above {
            [true, true, true] => Self::Above,
            [false, false, false] => Self::Below,
            _ => Self::Mixed,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Change {
    Hold,
    Open { notice: bool },
    Current { incident: Uuid, mute: Uuid },
    Recover { incident: Uuid, notice: bool },
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Decision {
    pub(super) ends_at: DateTime<Utc>,
    pub(super) evidence: Evidence,
    pub(super) minute_sums: [Option<i64>; 3],
    pub(super) observed_slots: u8,
    pub(super) change: Change,
}

impl Rule {
    pub(super) fn decide(&self, window: &Window, now: DateTime<Utc>) -> Option<Decision> {
        let ends_at = window.ends_at;
        if self.source != window.generation
            || self.last_window_end.is_some_and(|last| ends_at <= last)
            || self.last_decided_at.is_some_and(|last| now < last)
            || now < ends_at + WINDOW_GRACE
            || now >= ends_at + DECISION_AGE
        {
            return None;
        }
        let evidence = Evidence::of(window, self.minimum);
        let may_notify = self.mute.is_none_or(|mute| now >= mute.until);
        let change = match (evidence, self.active_incident) {
            (Evidence::Above, None) => Change::Open { notice: may_notify },
            (Evidence::Above, Some(incident)) => self.current_notice(incident, ends_at),
            (Evidence::Below, Some(incident)) => Change::Recover {
                incident,
                notice: may_notify,
            },
            _ => Change::Hold,
        };
        Some(Decision {
            ends_at,
            evidence,
            minute_sums: window.minute_sums,
            observed_slots: window.observed_slots,
            change,
        })
    }

    fn current_notice(&self, incident: Uuid, ends_at: DateTime<Utc>) -> Change {
        match self.mute {
            Some(mute) if mute.pending && ends_at - MINUTE >= mute.until => Change::Current {
                incident,
                mute: mute.epoch,
            },
            _ => Change::Hold,
        }
    }
}
