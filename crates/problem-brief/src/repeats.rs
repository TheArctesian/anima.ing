//! Equal entries as one row, so that a loop does not push the other entries out.

use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::facts::{Change, Event};

/// An entry that came `times` times; the entry has the time of the newest one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Repeated<T> {
    #[serde(flatten)]
    pub entry: T,
    pub times: usize,
    pub first_at: DateTime<Utc>,
}

/// An entry of a log.
pub trait Entry {
    fn at(&self) -> DateTime<Utc>;
    /// All of the entry is equal, but for its time.
    fn repeats(&self, other: &Self) -> bool;
}

impl Entry for Change {
    fn at(&self) -> DateTime<Utc> {
        self.at
    }

    fn repeats(&self, other: &Self) -> bool {
        self.actor == other.actor && self.action == other.action && self.detail == other.detail
    }
}

impl Entry for Event {
    fn at(&self) -> DateTime<Utc> {
        self.at
    }

    fn repeats(&self, other: &Self) -> bool {
        self.severity == other.severity && self.message == other.message
    }
}

/// `entries` with each group of equal ones as one row, the newest first.
pub fn repeats<T: Entry>(mut entries: Vec<T>) -> Vec<Repeated<T>> {
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.at()));
    let mut rows: Vec<Repeated<T>> = Vec::new();
    for entry in entries {
        if let Some(row) = rows.iter_mut().find(|row| row.entry.repeats(&entry)) {
            row.times += 1;
            row.first_at = entry.at();
        } else {
            rows.push(Repeated {
                times: 1,
                first_at: entry.at(),
                entry,
            });
        }
    }
    rows
}
