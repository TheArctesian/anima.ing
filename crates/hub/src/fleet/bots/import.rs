//! The import of the bots of other apps, and the Anima bot file (THR-292, task TH222 of
//! docs/proposals/agent-threads.md; K1 `botImportPreview` and `botExport`, R-800).
//!
//! The core is pure: files go in, drafts and skipped files come out ([`preview`]). Each source
//! has one reader in [`readers`], and only an allowed field comes across: the name, the
//! instructions, the program, the schedule with its time zone and the events. Each other field
//! is named in `left_out`, never with its value, and a file whose name may hold a secret is never
//! parsed ([`names::may_hold_a_secret`]). The reads of GitHub are in [`fetch`], through the GitHub
//! App of the hub only. Nothing here stores a file or writes a log line: the text of a file is
//! untrusted and may hold a secret (LOG-007, THR-280).

pub(super) mod fetch;
pub mod link;
mod model;
mod names;
mod readers;
#[cfg(test)]
mod tests;
mod timing;

pub use self::model::{Draft, Preview, Skip, Source, SourceFile};
pub use self::readers::anima::export;

use std::collections::BTreeSet;

use self::model::Found;
use super::definition::{INSTRUCTIONS_MAX, instructions_refusal};

/// The most files of one import (K1 `BotImportFile`).
pub const MOST_FILES: usize = 200;
/// The most bytes of one file.
pub const MOST_FILE_BYTES: usize = 256 * 1024;
/// The most bytes of all the files of one import.
pub const MOST_BYTES: usize = 900 * 1024;
/// The most drafts of one import: a profile can hold many jobs. A reader takes at most this many
/// jobs or schedules of one file, so a list of many empty jobs cannot copy the soul of a profile
/// into each one before the limit holds (TH224, finding 1).
pub(super) const MOST_DRAFTS: usize = 200;

/// The most names of fields that stay behind for one draft; past it, one entry says that more
/// stay behind (TH224, finding 4).
const MOST_LEFT_OUT: usize = 100;

/// Why the files of an import are refused before any is read. Fixed words: never a path or a
/// byte of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("Send at most 200 files.")]
    TooManyFiles,
    #[error("Send files of at most 256 KiB each.")]
    FileTooLarge,
    #[error("Send at most 900 KiB of files in all.")]
    TooManyBytes,
    #[error("Give each file a relative path with no '..' and no control character.")]
    BadPath,
}

/// Checks the limits of K1 `BotImportFile` on the files that a caller sent.
///
/// # Errors
/// The first limit that the files break.
pub fn check(files: &[SourceFile]) -> Result<(), Refused> {
    if files.len() > MOST_FILES {
        return Err(Refused::TooManyFiles);
    }
    if files.iter().any(|file| file.text.len() > MOST_FILE_BYTES) {
        return Err(Refused::FileTooLarge);
    }
    if files.iter().map(|file| file.text.len()).sum::<usize>() > MOST_BYTES {
        return Err(Refused::TooManyBytes);
    }
    if !files.iter().all(|file| names::is_relative_path(&file.path)) {
        return Err(Refused::BadPath);
    }
    Ok(())
}

/// The drafts that `files` of `source` give, and each file that gave none, with the reason.
/// A file whose name may hold a secret is skipped before it is parsed.
#[must_use]
pub fn preview(source: Source, files: Vec<SourceFile>) -> Preview {
    let mut skipped = Vec::new();
    let mut kept = Vec::new();
    for file in files {
        if names::may_hold_a_secret(&file.path) {
            skipped.push(Skip::new(&file.path, "not read: may hold a secret"));
        } else {
            kept.push(file);
        }
    }
    let mut drafts = Vec::new();
    let mut taken = BTreeSet::new();
    for found in readers::read(source, &kept) {
        match found.and_then(|found| finish(found, &mut taken, drafts.len())) {
            Ok(draft) => drafts.push(draft),
            Err(skip) => skipped.push(skip),
        }
    }
    Preview { drafts, skipped }
}

/// Each name once, in the order of the source, at most [`MOST_LEFT_OUT`] of them and then "more
/// fields". A set keeps the time linear for a file of many thousand keys.
fn distinct_names(names: Vec<String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut kept = Vec::new();
    for name in names {
        if kept.len() == MOST_LEFT_OUT {
            kept.push("more fields".to_owned());
            break;
        }
        if seen.insert(name.clone()) {
            kept.push(name);
        }
    }
    kept
}

/// A draft from what a reader found: control characters removed, the length checked, and a
/// valid name that no other draft of this import has.
fn finish(found: Found, taken: &mut BTreeSet<String>, made: usize) -> Result<Draft, Skip> {
    if made >= MOST_DRAFTS {
        return Err(Skip::new(
            &found.origin,
            "more drafts than one import gives",
        ));
    }
    let instructions = names::plain(&found.instructions);
    if instructions.chars().count() > INSTRUCTIONS_MAX {
        return Err(Skip::new(
            &found.origin,
            "instructions longer than 20,000 characters",
        ));
    }
    if instructions_refusal(&instructions).is_some() {
        return Err(Skip::new(&found.origin, "no instructions"));
    }
    let name = names::unique(&names::bot_name(&found.name), taken);
    let left_out = distinct_names(found.left_out);
    let events: BTreeSet<_> = found.events.into_iter().collect();
    Ok(Draft {
        origin: found.origin,
        name,
        program: found.program,
        instructions,
        schedule: found.schedule,
        events: events.into_iter().collect(),
        left_out,
    })
}
