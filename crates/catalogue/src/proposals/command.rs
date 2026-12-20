//! The proposals over a catalogue folder (HOST-067): `entries/`, `linuxserver/pins.json` and
//! `holds.json`. A list reads only. A write changes the files of one entry and `pins.json`, never
//! a second entry.

use std::{fs, io, path::Path};

use serde::Serialize;

use super::{
    ChangeError, Changed, Hold, HoldsError, Options, Outcome, Proposal, Registry, change, holds,
    propose, stale,
};
use crate::{ReadError, Recipe, fields::COMPOSE, read};

const ENTRIES: &str = "entries";
const PINS: &str = "linuxserver/pins.json";
const HOLDS: &str = "holds.json";
const ENTRY: &str = "entry.json";

#[derive(Clone, Copy, Debug, Default)]
pub struct Request<'a> {
    /// One entry, or each entry of the catalogue.
    pub entry: Option<&'a str>,
    pub options: Options,
}

/// The outcome of each entry of a list, by its kind.
#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub proposed: Vec<Proposal>,
    pub current: Vec<Current>,
    pub held: Vec<Hold>,
    pub deprecated: Vec<String>,
    pub skipped: Vec<Skipped>,
}

/// An entry with no newer version in its major version.
#[derive(Debug, Serialize)]
pub struct Current {
    pub entry: String,
    /// The newest version outside the major version, which only `--major` proposes.
    pub newer_major: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Skipped {
    pub entry: String,
    pub reason: &'static str,
    pub detail: String,
}

/// What a write changed, and what it leaves to the person.
#[derive(Debug, Serialize)]
pub struct Written {
    pub proposal: Proposal,
    /// Each file that it wrote, from the catalogue folder.
    pub files: Vec<String>,
    /// The note of the new version, which the person writes (HOST-057).
    pub version_notes: String,
    /// Each comment line of a Compose file that names the old version, as `file:line`.
    pub comments: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error(transparent)]
    Folder(#[from] ReadError),
    #[error("a file of the catalogue cannot be read or written")]
    File(#[from] io::Error),
    #[error(transparent)]
    Holds(#[from] HoldsError),
    #[error("the catalogue has no entry {0}")]
    NoEntry(String),
    #[error("a write names the one entry that it changes")]
    NoEntryNamed,
    #[error("{entry}: nothing to write ({reason})")]
    NotProposed { entry: String, reason: String },
    #[error("{0}: {1}")]
    Change(String, #[source] ChangeError),
}

struct Catalogue {
    recipes: Vec<Recipe>,
    holds: Vec<Hold>,
}

fn open(folder: &Path) -> Result<Catalogue, CommandError> {
    let recipes = read(&folder.join(ENTRIES))?;
    let holds = holds(&fs::read_to_string(folder.join(HOLDS))?, &recipes)?;
    Ok(Catalogue { recipes, holds })
}

fn one<'a>(recipes: &'a [Recipe], id: &str) -> Result<&'a Recipe, CommandError> {
    (recipes.iter())
        .find(|recipe| recipe.folder == id)
        .ok_or_else(|| CommandError::NoEntry(id.to_owned()))
}

/// The proposal of each entry of `request`, or why there is none. It writes nothing.
///
/// # Errors
/// [`CommandError`] when the folder or the hold list cannot be read, or the entry is not there.
pub fn list(
    folder: &Path,
    request: Request<'_>,
    registry: &mut impl Registry,
) -> Result<Report, CommandError> {
    let catalogue = open(folder)?;
    let recipes = match request.entry {
        Some(id) => vec![one(&catalogue.recipes, id)?],
        None => catalogue.recipes.iter().collect(),
    };
    let mut report = Report::default();
    for recipe in recipes {
        let entry = recipe.folder.clone();
        match propose(recipe, &catalogue.holds, registry, request.options) {
            Outcome::Proposed(proposal) => report.proposed.push(proposal),
            Outcome::Current { newer_major } => report.current.push(Current { entry, newer_major }),
            Outcome::Held(hold) => report.held.push(hold),
            Outcome::Deprecated => report.deprecated.push(entry),
            Outcome::Skipped(skip) => report.skipped.push(Skipped {
                entry,
                reason: skip.code(),
                detail: skip.to_string(),
            }),
        }
    }
    Ok(report)
}

fn reason(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Proposed(_) => String::new(),
        Outcome::Current { newer_major: None } => "no newer version".to_owned(),
        Outcome::Current {
            newer_major: Some(version),
        } => {
            format!("no newer version in its major version; {version} needs --major")
        }
        Outcome::Held(hold) => format!("held at {}: {}", hold.version, hold.reason),
        Outcome::Deprecated => "deprecated".to_owned(),
        Outcome::Skipped(skip) => skip.to_string(),
    }
}

/// Writes each changed file of the entry folder and `pins.json`, and names each one.
fn save(folder: &Path, before: &Recipe, changed: &Changed) -> io::Result<Vec<String>> {
    let after = &changed.recipe;
    let mut texts = vec![
        (ENTRY, before.entry.as_ref(), after.entry.as_ref()),
        (COMPOSE, before.compose.as_ref(), after.compose.as_ref()),
    ];
    for (old, new) in before.gpu_forms.iter().zip(&after.gpu_forms) {
        texts.push((old.backend.file(), Some(&old.compose), Some(&new.compose)));
    }
    let mut written = Vec::new();
    for (name, old, new) in texts {
        if let Some(new) = new.filter(|new| Some(*new) != old) {
            let path = format!("{ENTRIES}/{}/{name}", before.folder);
            fs::write(folder.join(&path), new)?;
            written.push(path);
        }
    }
    if let Some(pins) = &changed.pins {
        fs::write(folder.join(PINS), pins)?;
        written.push(PINS.to_owned());
    }
    Ok(written)
}

/// Writes the proposal of the one entry of `request`. `today` is the day of the reads,
/// `YYYY-MM-DD`.
///
/// # Errors
/// [`CommandError`] when `request` names no entry, the entry has no proposal, the change is
/// refused, or a file cannot be read or written.
pub fn write(
    folder: &Path,
    request: Request<'_>,
    registry: &mut impl Registry,
    today: &str,
) -> Result<Written, CommandError> {
    let id = request.entry.ok_or(CommandError::NoEntryNamed)?;
    let catalogue = open(folder)?;
    let recipe = one(&catalogue.recipes, id)?;
    let proposal = match propose(recipe, &catalogue.holds, registry, request.options) {
        Outcome::Proposed(proposal) => proposal,
        other => {
            let reason = reason(&other);
            return Err(CommandError::NotProposed {
                entry: id.to_owned(),
                reason,
            });
        }
    };
    let pins = fs::read_to_string(folder.join(PINS))?;
    let changed = change(recipe, &proposal, &pins, today)
        .map_err(|error| CommandError::Change(id.to_owned(), error))?;
    let files = save(folder, recipe, &changed)?;
    Ok(Written {
        comments: stale(&changed.recipe, &proposal.from),
        version_notes: format!("add the note of {} to version_notes", proposal.to),
        files,
        proposal,
    })
}
