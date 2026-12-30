//! What the state of the backups means for the first page.
use super::{
    known,
    part::{Part, Reason},
    shape::{Need, Page, Severity},
};
use crate::linux::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// The words of the backup program, and `test_failed`, which its places tell.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    NotSetUp,
    NeedsPerson,
    Failed,
    Incomplete,
    Late,
    TestFailed,
    TargetAway,
    NotTested,
    Running,
    Waiting,
    Ok,
}

/// The part of the home. It names no drive and no path.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Copies {
    pub state: State,
    /// Everything that is backed up has a complete copy from this time or later. Null while
    /// something has none.
    pub copied_at: Option<u64>,
    pub next_at: Option<u64>,
    /// How many apps, virtual machines and agent workspaces are not backed up yet. Null when the
    /// machine cannot count them.
    pub not_covered: Option<usize>,
}

/// The part, with the needs that only the whole status tells.
pub struct Backups {
    pub part: Part<Copies>,
    pub needs: Vec<Need>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    state: State,
    schedule: Schedule,
    places: Vec<Value>,
    things: Vec<Row>,
    not_covered: Vec<Gap>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Schedule {
    next_at: Option<u64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    thing: String,
    state: State,
    copied_at: Option<u64>,
}

#[derive(Deserialize)]
struct Gap {
    kind: String,
    why: String,
    names: Option<Vec<String>>,
}

/// A nightly copy may miss one night before it is too old to count.
const RECENT_SECONDS: u64 = 48 * 60 * 60;

impl State {
    fn concern(self) -> Option<&'static str> {
        Some(match self {
            Self::NeedsPerson => "backup-needs-person",
            Self::Failed => "backup-failed",
            Self::Incomplete => "backup-incomplete",
            Self::Late => "backup-late",
            Self::TestFailed => "backup-test-failed",
            Self::NotSetUp
            | Self::TargetAway
            | Self::NotTested
            | Self::Running
            | Self::Waiting
            | Self::Ok => return None,
        })
    }
}

impl Status {
    /// The state, where a failed test of a place in use outranks all but the worse states.
    fn shown(&self) -> State {
        let failed =
            |place: &Value| place["state"] != "needs_key" && has(place, "/test/state", "failed");
        match self.state {
            State::TargetAway | State::NotTested | State::Running | State::Waiting | State::Ok
                if self.places.iter().any(failed) =>
            {
                State::TestFailed
            }
            state => state,
        }
    }
}

fn has(place: &Value, member: &str, word: &str) -> bool {
    place.pointer(member).is_some_and(|state| state == word)
}

impl Copies {
    /// The backups run, and everything has a recent copy.
    pub fn current(&self, now: u64) -> bool {
        let age = self.copied_at.and_then(|at| now.checked_sub(at));
        matches!(self.state, State::Ok | State::Running)
            && age.is_some_and(|age| age <= RECENT_SECONDS)
    }
}

impl Backups {
    /// From the answer of the program, or from the lack of one.
    pub fn of(answer: Result<Value>) -> Self {
        let part = match answer {
            Ok(status) => match serde_json::from_value::<Status>(status) {
                Ok(status) => return Self::read(&status),
                // A word that this version does not know is never taken for a good one.
                Err(_) => Part::Unavailable {
                    reason: Reason::NotReported,
                },
            },
            Err(Error::Io(cause)) if cause.kind() == std::io::ErrorKind::NotFound => {
                Part::Unsupported
            }
            Err(_) => Part::Unavailable {
                reason: Reason::Failed,
            },
        };
        Self {
            part,
            needs: Vec::new(),
        }
    }

    fn read(status: &Status) -> Self {
        let not_covered = status
            .not_covered
            .iter()
            .filter(|gap| gap.kind != "folders" && gap.why == "not_backed_up_yet")
            .map(|gap| gap.names.as_ref().map(Vec::len))
            .sum();
        Self {
            part: known(Copies {
                state: status.shown(),
                copied_at: copied_at(&status.things),
                next_at: status.schedule.next_at,
                not_covered,
            }),
            needs: needs(status),
        }
    }
}

/// A thing counts with its newest copy at any place, and the list with its oldest thing.
fn copied_at(rows: &[Row]) -> Option<u64> {
    let mut things: BTreeMap<&str, Option<u64>> = BTreeMap::new();
    for row in rows {
        let newest = things.entry(&row.thing).or_default();
        *newest = (*newest).max(row.copied_at);
    }
    things.into_values().min().flatten()
}

fn needs(status: &Status) -> Vec<Need> {
    let rows = status.things.iter();
    let affected = rows.filter(|row| row.state == status.state).count().max(1);
    let waiting = status.places.iter().filter(|place| waits(place)).count();
    let mut needs: Vec<_> = status
        .shown()
        .concern()
        .map(|id| need(id, affected))
        .into_iter()
        .collect();
    if waiting > 0 && status.state != State::NeedsPerson {
        needs.push(need("backup-needs-person", waiting));
    }
    needs
}

/// The copies or the cleanup at the place stop until a person acts. A cleanup that a failed test
/// holds has the need of that test, and one that the clock holds goes on by itself.
fn waits(place: &Value) -> bool {
    has(place, "/state", "needs_key")
        || has(place, "/cleanup/state", "held")
            && !["test_failed", "clock_behind", "clock_not_set"]
                .iter()
                .any(|reason| has(place, "/cleanup/reason", reason))
}

fn need(id: &str, count: usize) -> Need {
    Need {
        id: id.to_owned(),
        severity: Severity::Warning,
        page: Page::Backups,
        count,
    }
}
