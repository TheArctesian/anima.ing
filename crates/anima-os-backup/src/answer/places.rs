//! Places that hold copies, and drives that could become one.
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::thing::Thing;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Places {
    pub places: Vec<Place>,
    pub candidates: Vec<Candidate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OnePlace {
    pub place: Place,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Place {
    pub id: Uuid,
    pub name: String,
    pub kind: PlaceKind,
    pub state: PlaceState,
    pub access: Access,
    pub drive: PlaceDrive,
    pub recovery_key: RecoveryKey,
    pub added_at: i64,
    pub last_copy_at: Option<i64>,
    pub test: Test,
    pub cleanup: Cleanup,
    /// A server that someone else took over could erase these copies. True for each USB drive.
    pub server_can_erase: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaceKind {
    UsbDrive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaceState {
    /// Copies are off until the recovery key is made and typed back.
    NeedsKey,
    Ready,
    /// The drive is not plugged in.
    Away,
    /// The drive is here, but the expected copies are not on it or its key does not open them.
    NeedsPerson,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Access {
    ReadWrite,
    /// Copies of an earlier server, until a person confirms that it is off.
    ReadOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlaceDrive {
    pub file_system: String,
    pub model: Option<String>,
    pub size_bytes: Option<u64>,
    /// As it was at `seen_at`.
    pub free_bytes: Option<u64>,
    pub seen_at: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecoveryKey {
    pub state: KeyState,
    pub checked_at: Option<i64>,
    /// A newer key was shown but not typed back. Until then the earlier one opens the copies.
    pub pending: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyState {
    Missing,
    /// It was shown, but the person has not typed it back.
    NotChecked,
    Checked,
    /// It was checked more than a year ago.
    AskAgain,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Test {
    pub state: TestState,
    pub at: Option<i64>,
    pub next_at: Option<i64>,
    /// The last result of each thing that has copies here.
    pub things: Vec<TestedThing>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TestedThing {
    pub thing: Thing,
    pub result: HowTested,
    /// When files of it last came back and were compared. That can be an earlier test.
    pub at: Option<i64>,
    pub files: u64,
    pub bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HowTested {
    /// Every file of the newest complete copy.
    Whole,
    /// Some files, chosen by chance, so that each test takes others.
    Sample,
    /// Nothing of it came back in the last month and a half, for example because it has no complete
    /// copy or no file of it fits on this server.
    NotTested,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestState {
    /// There was no test yet.
    Waiting,
    /// All files of each thing came back from the copies. Nothing was started from them.
    FilesChecked,
    /// The files that came back were good, but not every file of each thing came back.
    PartlyChecked,
    Failed,
    /// The server has too little free space to bring files back.
    NoSpace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Cleanup {
    pub state: CleanupState,
    /// Why it is held.
    pub reason: Option<HeldBy>,
    pub last_at: Option<i64>,
    pub next_at: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupState {
    Scheduled,
    /// No old copy is deleted until a person agrees.
    Held,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeldBy {
    ChangedALot,
    /// A later test that passes ends this too.
    TestFailed,
    /// The age of the copies is not known. It ends by itself when the server gets the time.
    ClockNotSet,
}

/// A drive that is plugged in. Nothing here formats or erases it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Candidate {
    /// What `place add` and `adopt` take. Absent when the drive has no file system.
    pub file_system: Option<String>,
    pub model: Option<String>,
    pub label: Option<String>,
    pub format: Option<String>,
    pub size_bytes: u64,
    /// Absent when the drive could not be opened to look.
    pub free_bytes: Option<u64>,
    /// Copies of an Anima OS server are on it, so `adopt` can open it.
    pub holds_copies: bool,
    /// Why it cannot be chosen.
    pub problem: Option<Problem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Problem {
    /// The server uses the drive for itself.
    InUse,
    /// The drive is a place already.
    AlreadyAdded,
    /// The drive has no file system that the server can write.
    NotFormatted,
}

/// The only answer that holds the key. It is not stored and not shown again.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewKey {
    pub place: Uuid,
    pub recovery_key: String,
    pub warning: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Checked {
    pub place: Uuid,
    pub checked_at: i64,
    /// Copies start at this time.
    pub next_at: Option<i64>,
    pub warning: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Cleaned {
    pub place: Uuid,
    pub cleanup: Cleanup,
    /// The number of old copies that this run deleted.
    pub removed: u64,
}
