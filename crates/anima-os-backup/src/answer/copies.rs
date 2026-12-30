//! Stored copies, what is in them, and what came back from them.
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Place;
use crate::{
    failure::Reason,
    thing::{CopyId, Thing},
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Copies {
    /// Newest first.
    pub copies: Vec<Copy>,
    /// The places that are not plugged in. They are in `unreachable` too.
    pub away: Vec<Uuid>,
    /// Each place that could not be asked, so copies there are missing from the list.
    pub unreachable: Vec<Unreachable>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Unreachable {
    pub place: Uuid,
    pub reason: Reason,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Copy {
    pub copy: CopyId,
    pub place: Uuid,
    pub thing: Thing,
    /// Absent when neither this server nor the settings beside the copy name it.
    pub name: Option<String>,
    pub at: i64,
    pub files: Option<u64>,
    pub bytes: Option<u64>,
    pub complete: bool,
    /// A person started it.
    pub asked: bool,
    /// The cleanup never deletes it.
    pub kept: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Files {
    pub copy: CopyId,
    /// `/` is the top of the copied folder.
    pub path: String,
    pub entries: Vec<File>,
    /// The number to pass as `--first` for the next page. Absent on the last page.
    pub next: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct File {
    pub name: String,
    pub path: String,
    /// `file`, `dir`, `symlink`, or another kind that a person cannot open.
    pub kind: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Runs {
    pub runs: Vec<Run>,
}

/// One try to copy one thing to one place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Run {
    /// Absent when the work did not start, for example because the drive is away.
    pub job: Option<Uuid>,
    pub thing: Thing,
    pub place: Uuid,
    /// Present when a copy was stored, also an incomplete one.
    pub copy: Option<CopyId>,
    pub files: Option<u64>,
    pub bytes: Option<u64>,
    pub added_bytes: Option<u64>,
    /// Absent when the copy is complete.
    pub reason: Option<Reason>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RestoreDone {
    pub job: Uuid,
    pub copy: CopyId,
    pub thing: Thing,
    pub files: u64,
    pub bytes: u64,
    /// Where the files are now. The live files did not change.
    pub path: PathBuf,
    /// The new shared folder that holds them. No application or person may open it yet. Absent
    /// for the server settings.
    pub folder: Option<NewFolder>,
}

/// A restore of the last time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BroughtBack {
    pub job: Uuid,
    pub thing: Thing,
    /// The shared folder with the files, and its name now. Absent for the server settings.
    pub folder: Option<Uuid>,
    pub name: Option<String>,
    pub path: PathBuf,
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewFolder {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Adopted {
    pub place: Place,
    /// Absent when the drive holds no copy of the server settings.
    pub server: Option<ServerName>,
    pub things: Vec<AdoptedThing>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ServerName {
    pub name: String,
    pub copied_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdoptedThing {
    pub thing: Thing,
    /// Absent when no copy of the server settings names it.
    pub name: Option<String>,
    pub copies: usize,
    /// The newest complete copy, or the newest one when none is complete.
    pub copy: CopyId,
    pub at: i64,
    pub bytes: Option<u64>,
    pub complete: bool,
}

/// The people in a copy of the settings. No password and no key of one is here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PeopleInCopy {
    pub copy: CopyId,
    pub people: Vec<EarlierPerson>,
    /// How many people this server has now. They come back only to a server with none.
    pub present: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EarlierPerson {
    pub name: String,
    pub folders: Vec<EarlierFolder>,
}

/// A folder of the earlier server that a person may open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EarlierFolder {
    pub id: Uuid,
    /// Its name at the time of the copy, when the copy says it.
    pub name: Option<String>,
    /// `read` or `write`.
    pub right: String,
    /// The folder here that was restored from it. Without one the person gets no access.
    pub folder: Option<NewFolder>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PeopleBack {
    pub job: Uuid,
    pub copy: CopyId,
    /// The state of sharing, as `anima-os-sharing` says it.
    pub state: String,
}
