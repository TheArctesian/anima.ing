//! Whether the catalogue offers an update of an installed application (HOST-065, HOST-066), and
//! the notes of the versions that the update crosses (HOST-057). Pure: the caller reads the
//! record, the catalogue and the skips (HOST-056).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use std::cmp::Ordering;

use async_graphql::Enum;
use catalogue::entry::VersionNote;

use super::{Installed, Listed};

/// An installed application against the catalogue that the hub ships (K1
/// `CatalogueApplicationState`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "CatalogueApplicationState")]
pub enum State {
    /// The catalogue pins the version of the install, at no higher revision.
    UpToDate,
    /// The catalogue pins another version, or a higher revision of the entry.
    Update,
    /// That update is skipped until the catalogue pins another version or recipe (HOST-056).
    Skipped,
    /// The entry is no longer in the catalogue: the application keeps running, with no update.
    LeftCatalogue,
}

/// A skip of the version of an entry on the device: the skipped version and the revision of
/// the recipe at the skip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Skipped<'a> {
    pub version: &'a str,
    pub recipe_revision: &'a str,
}

/// The state of `installed` against `listed`, the entry that the catalogue lists now (`None`
/// when it left the catalogue), with the skips of the entry on the device.
#[must_use]
pub fn offer(installed: &Installed, listed: Option<&Listed>, skipped: &[Skipped<'_>]) -> State {
    let Some(listed) = listed else {
        return State::LeftCatalogue;
    };
    let pinned = &listed.entry;
    if pinned.version == installed.version && pinned.anima.revision <= installed.revision {
        return State::UpToDate;
    }
    let skips_this = |skip: &Skipped<'_>| {
        skip.version == pinned.version && skip.recipe_revision == listed.revision
    };
    if skipped.iter().any(skips_this) {
        State::Skipped
    } else {
        State::Update
    }
}

/// The notes of each version that an update from `installed` to `offered` crosses, newest
/// first, as the entry gives them (newest first): from the note of `offered` down to the one
/// above `installed`. When `installed` has no note, a note counts when its version is newer.
#[must_use]
pub fn notes_between<'a>(
    notes: &'a [VersionNote],
    installed: &str,
    offered: &str,
) -> Vec<&'a VersionNote> {
    if installed == offered {
        return Vec::new();
    }
    let start = (notes.iter())
        .position(|note| note.version == offered)
        .unwrap_or(0);
    let crossed = &notes[start..];
    match crossed.iter().position(|note| note.version == installed) {
        Some(end) => crossed[..end].iter().collect(),
        None => (crossed.iter())
            .filter(|note| order(&note.version, installed) == Ordering::Greater)
            .collect(),
    }
}

/// The parts of a version: runs of digits and runs of other characters, with no leading `v`
/// and no separator.
fn parts(version: &str) -> Vec<&str> {
    let version = version.strip_prefix('v').unwrap_or(version);
    let mut found = Vec::new();
    let mut start = None;
    let mut digits = false;
    for (at, character) in version.char_indices() {
        let separator = matches!(character, '.' | '-' | '+' | '_');
        let digit = character.is_ascii_digit();
        if let Some(from) = start
            && (separator || digit != digits)
        {
            found.push(&version[from..at]);
            start = None;
        }
        if !separator && start.is_none() {
            (start, digits) = (Some(at), digit);
        }
    }
    found.extend(start.map(|from| &version[from..]));
    found
}

/// The order of two versions, part by part: numbers by their value, other parts as text; a
/// version with more parts is newer when the shared parts are equal.
fn order(left: &str, right: &str) -> Ordering {
    let (left, right) = (parts(left), parts(right));
    for (one, other) in left.iter().zip(&right) {
        let numbers = (one.parse::<u64>(), other.parse::<u64>());
        let found = match numbers {
            (Ok(one), Ok(other)) => one.cmp(&other),
            _ => one.cmp(other),
        };
        if found != Ordering::Equal {
            return found;
        }
    }
    left.len().cmp(&right.len())
}
