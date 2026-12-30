//! How old a saved reading is. A drive that hangs or a timer that stopped leaves the last file in
//! place, so a file that can be read is not yet a reading of now.
use chrono::{DateTime, TimeDelta, Utc};
use serde::Serialize;

/// The timer reads the health every six hours, so two readings were missed.
pub const DRIVES_LIMIT: TimeDelta = TimeDelta::hours(13);
/// The timer measures the usage every hour, so two readings were missed.
pub const USAGE_LIMIT: TimeDelta = TimeDelta::hours(3);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum Age {
    Known {
        seconds: i64,
    },
    Stale {
        seconds: i64,
    },
    /// The time cannot be read, or it is in the future.
    Unknown,
}

impl Age {
    pub fn of(read_at: &str, limit: TimeDelta, now: DateTime<Utc>) -> Self {
        let Some(age) = since(read_at, now) else {
            return Self::Unknown;
        };
        let seconds = age.num_seconds();
        if age > limit {
            Self::Stale { seconds }
        } else {
            Self::Known { seconds }
        }
    }
}

/// `None` for a time that cannot be read or that is in the future.
pub fn since(at: &str, now: DateTime<Utc>) -> Option<TimeDelta> {
    let at = DateTime::parse_from_rfc3339(at).ok()?;
    let age = now.signed_duration_since(at);
    (age >= TimeDelta::zero()).then_some(age)
}
