//! The revision of an entry, its deprecation (HOST-065) and the notes of each pinned version
//! (HOST-057), task H316.

use compose_rules::forms::is_name;

use crate::{
    Code, Finding, Recipe,
    entry::{Deprecated, Entry},
    fields::is_plain,
};

/// The most characters of the note of a deprecation.
const LONGEST_REASON: usize = 120;
/// The most characters of the notes of one version.
const LONGEST_NOTE: usize = 300;
/// The most characters of the version of a note.
const LONGEST_VERSION: usize = 64;

/// A version as an entry gives it: one word with no control character.
fn is_version(text: &str) -> bool {
    (1..=LONGEST_VERSION).contains(&text.chars().count())
        && !text
            .chars()
            .any(|found| found.is_whitespace() || found.is_control())
}

/// The checks of one entry: the revision is from 1, the deprecation names a different entry with
/// a plain note, and each version has one note of plain text.
pub(crate) fn check(entry: &Entry) -> Vec<Code> {
    let anima = &entry.anima;
    let mut codes = Vec::new();
    if anima.revision == 0 {
        codes.push(Code::RevisionNotPermitted);
    }
    let deprecated = anima.deprecated.as_ref().is_none_or(|deprecated| {
        is_plain(&deprecated.note, LONGEST_REASON)
            && (deprecated.replacement.as_deref())
                .is_none_or(|replacement| is_name(replacement) && replacement != entry.id)
    });
    if !deprecated {
        codes.push(Code::DeprecatedNotPermitted);
    }
    let mut versions: Vec<&str> = (anima.version_notes.iter())
        .map(|notes| notes.version.as_str())
        .collect();
    versions.sort_unstable();
    versions.dedup();
    let notes = versions.len() == anima.version_notes.len()
        && (anima.version_notes.iter())
            .all(|notes| is_version(&notes.version) && is_plain(&notes.note, LONGEST_NOTE));
    if !notes {
        codes.push(Code::VersionNotesNotPermitted);
    }
    codes
}

/// The deprecation of the entry of `recipe`; `None` for an entry that is not deprecated or that
/// is not readable (the static test refuses the second).
fn deprecation(recipe: &Recipe) -> Option<Deprecated> {
    let entry: Entry = serde_json::from_str(recipe.entry.as_deref()?).ok()?;
    entry.anima.deprecated
}

/// The check of the catalogue as a whole: the replacement of each deprecated entry is an entry
/// of `recipes` that is not deprecated (`replacement_not_permitted`).
#[must_use]
pub fn replacements(recipes: &[Recipe]) -> Vec<Finding> {
    let sound = |replacement: &str| {
        (recipes.iter())
            .find(|recipe| recipe.folder == replacement)
            .is_some_and(|recipe| recipe.entry.is_some() && deprecation(recipe).is_none())
    };
    recipes
        .iter()
        .filter(|recipe| {
            deprecation(recipe)
                .and_then(|deprecated| deprecated.replacement)
                .is_some_and(|replacement| !sound(&replacement))
        })
        .map(|recipe| Finding {
            recipe: recipe.folder.clone(),
            code: Code::ReplacementNotPermitted,
        })
        .collect()
}
