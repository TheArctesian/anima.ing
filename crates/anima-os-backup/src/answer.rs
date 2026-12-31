//! The JSON that the program answers. The console and the hub read these shapes, and `samples/`
//! holds one real example of each. All times are seconds since 1970.
mod copies;
mod places;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    failure::{Failure, Reason},
    manifest::LeftOut,
    thing::{CopyId, Thing},
};
pub use copies::{
    Adopted, AdoptedThing, BroughtBack, Copies, Copy, EarlierFolder, EarlierPerson, File, Files,
    NewFolder, PeopleBack, PeopleInCopy, RestoreDone, Run, Runs, ServerName, Unreachable,
};
pub use places::{
    Access, Candidate, Checked, Cleaned, Cleanup, CleanupState, HeldBy, HowTested, KeyState,
    NewKey, OnePlace, Place, PlaceDrive, PlaceKind, PlaceState, Places, Problem, RecoveryKey, Test,
    TestState, TestedThing,
};

/// The one object on standard output: `{"version":1,"ok":true,"data":…}` or
/// `{"version":1,"ok":false,"error":{"code","message","retry"}}`.
///
/// # Errors
/// The answer cannot be written as JSON.
pub fn reply<T: Serialize>(result: &Result<T, Failure>) -> serde_json::Result<String> {
    #[derive(Serialize)]
    struct Reply<'a, T> {
        version: u32,
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        data: Option<&'a T>,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<&'a Failure>,
    }
    serde_json::to_string(&Reply {
        version: 1,
        ok: result.is_ok(),
        data: result.as_ref().ok(),
        error: result.as_ref().err(),
    })
}

/// How the copies are, worst first. Of several, a person sees the worst.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Health {
    /// No place with a checked recovery key exists, so nothing is copied.
    NotSetUp,
    NeedsPerson,
    Failed,
    Incomplete,
    Late,
    TargetAway,
    NotTested,
    Running,
    /// The first copy has not started yet.
    Waiting,
    Ok,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Status {
    pub state: Health,
    pub schedule: Nightly,
    pub places: Vec<Place>,
    /// One row for each thing at each place; with no place, one row for each thing.
    pub things: Vec<ThingRow>,
    pub not_covered: Vec<NotCovered>,
    /// The last restores whose files are still on this server, newest first.
    pub restored: Vec<BroughtBack>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nightly {
    /// Hours and minutes in the time zone of the server, for example `03:00`.
    pub at: String,
    pub time_zone: String,
    /// Absent while copies are off.
    pub next_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ThingRow {
    pub thing: Thing,
    pub name: String,
    pub place: Option<Uuid>,
    pub state: Health,
    /// The newest complete copy.
    pub copied_at: Option<i64>,
    pub copy: Option<CopyId>,
    pub next_at: Option<i64>,
    /// Why the last try did not make a complete copy.
    pub reason: Option<Reason>,
    /// The running job. Its progress is in the job list of the server.
    pub job: Option<Uuid>,
}

/// Something on this server that no copy holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NotCovered {
    pub kind: Uncovered,
    pub why: WhyNot,
    /// Absent when the server cannot tell which ones exist.
    pub names: Option<Vec<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Uncovered {
    Apps,
    Workspaces,
    Folders,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WhyNot {
    NotBackedUpYet,
    /// The person put the folder in Removed.
    InRemoved,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Plan {
    pub things: Vec<PlannedThing>,
    pub not_covered: Vec<NotCovered>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlannedThing {
    pub thing: Thing,
    pub name: String,
    pub parts: Vec<PlannedPart>,
    /// The applications that stop for a moment.
    pub stops: Vec<String>,
    pub left_out: Vec<LeftOut>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlannedPart {
    pub name: String,
    pub bytes: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CancelAsked {
    pub job: Uuid,
    pub cancel_requested: bool,
}
