//! Times as the pages read them, to the second and in UTC.
use chrono::{DateTime, SecondsFormat, TimeDelta, Utc};

pub fn now() -> String {
    text(Utc::now())
}

pub fn text(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub fn hours_before(at: DateTime<Utc>, hours: u64) -> Option<String> {
    let past = TimeDelta::try_hours(i64::try_from(hours).ok()?)?;
    at.checked_sub_signed(past).map(text)
}
