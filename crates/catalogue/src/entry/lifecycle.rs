//! The life of an entry across its changes: the notes of each pinned version (HOST-057) and its
//! deprecation (HOST-065, task H316).

use serde::Deserialize;

/// The notes of one pinned version, which the person who pins it writes in plain text.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VersionNote {
    /// The `version` of the entry that the note is for.
    pub version: String,
    pub note: String,
}

/// An entry that is not installed again. An installed copy keeps running and shows the entry
/// that replaces it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deprecated {
    /// The identifier of the entry that replaces it: an entry of the catalogue that is not
    /// deprecated. Absent when no entry replaces it.
    pub replacement: Option<String>,
    /// Why, in plain text.
    pub note: String,
}
