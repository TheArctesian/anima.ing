//! Tests of the proposals of newer pinned versions (HOST-067, task H318), with a registry that
//! answers from a list: no test reaches a network.

mod change;
mod choice;
mod command;
mod holds;
mod tag;

use std::{fmt::Write as _, path::Path};

use chrono::{DateTime, Utc};
use sha2::{Digest as _, Sha256};

use super::{Manifest, NotRead, Registry};
use crate::{Recipe, entry::Entry, file::bare, read};

/// A registry that has the tags it was given, each with a digest of its name.
#[derive(Default)]
pub(super) struct Fake {
    tags: Vec<(String, String)>,
    /// The time at which the image of each repository and tag or digest was built; none for
    /// each other.
    times: Vec<(String, String, DateTime<Utc>)>,
    /// Each repository and tag of a read of a manifest.
    pub(super) reads: Vec<(String, String)>,
    /// Each repository of a read of the tags.
    pub(super) listed: Vec<String>,
}

pub(super) fn digest(repository: &str, tag: &str) -> String {
    let mut text = String::from("sha256:");
    for byte in Sha256::digest(format!("{repository}:{tag}")) {
        write!(text, "{byte:02x}").expect("a String takes text");
    }
    text
}

impl Fake {
    pub(super) fn with(tags: &[(&str, &str)]) -> Self {
        Self {
            tags: (tags.iter())
                .map(|(repository, tag)| ((*repository).to_owned(), (*tag).to_owned()))
                .collect(),
            ..Self::default()
        }
    }

    pub(super) fn built_at(&mut self, repository: &str, reference: &str, day: &str) {
        let time = format!("{day}T00:00:00Z").parse().expect("a time");
        (self.times).push((repository.to_owned(), reference.to_owned(), time));
    }

    pub(super) fn add(&mut self, repository: &str, tag: &str) {
        self.tags.push((repository.to_owned(), tag.to_owned()));
    }

    /// The tags of a release `version` of each image of `recipe`: the tag of the image with the
    /// version of the entry replaced, as an upstream project publishes them.
    pub(super) fn release(&mut self, recipe: &Recipe, version: &str) {
        let entry = entry(recipe);
        for image in &entry.anima.images {
            let repository = image
                .image
                .split_once('@')
                .map_or("", |(repository, _)| repository);
            self.add(repository, &image.tag);
            self.add(
                repository,
                &image.tag.replace(bare(&entry.version), version),
            );
        }
    }
}

impl Registry for Fake {
    fn tags(&mut self, repository: &str) -> Result<Vec<String>, NotRead> {
        self.listed.push(repository.to_owned());
        let tags = (self.tags.iter()).filter(|(listed, _)| listed == repository);
        Ok(tags.map(|(_, tag)| tag.clone()).collect())
    }

    fn manifest(&mut self, repository: &str, tag: &str) -> Result<Manifest, NotRead> {
        self.reads.push((repository.to_owned(), tag.to_owned()));
        let there = (self.tags.iter()).any(|listed| listed.0 == repository && listed.1 == tag);
        there
            .then(|| Manifest {
                digest: digest(repository, tag),
                platforms: [
                    "linux/arm64",
                    "unknown/unknown",
                    "linux/amd64",
                    "linux/arm64",
                ]
                .map(str::to_owned)
                .to_vec(),
            })
            .ok_or(NotRead::Missing)
    }

    fn built(
        &mut self,
        repository: &str,
        reference: &str,
    ) -> Result<Option<DateTime<Utc>>, NotRead> {
        self.reads
            .push((repository.to_owned(), reference.to_owned()));
        let found =
            (self.times.iter()).find(|(at, named, _)| at == repository && named == reference);
        Ok(found.map(|(_, _, time)| *time))
    }
}

pub(super) fn crate_folder() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The recipe of the shipped entry `id`.
pub(super) fn shipped(id: &str) -> Recipe {
    let recipes = read(&crate_folder().join("entries")).expect("the entries folder is readable");
    (recipes.into_iter())
        .find(|recipe| recipe.folder == id)
        .expect("the entry ships")
}

pub(super) fn entry(recipe: &Recipe) -> Entry {
    serde_json::from_str(recipe.entry.as_deref().expect("an entry file")).expect("an entry")
}

/// `recipe` with its entry changed by `edit`, as JSON with no layout.
pub(super) fn edited(recipe: &Recipe, edit: impl FnOnce(&mut serde_json::Value)) -> Recipe {
    let mut value: serde_json::Value =
        serde_json::from_str(recipe.entry.as_deref().expect("an entry file")).expect("JSON");
    edit(&mut value);
    Recipe {
        entry: Some(value.to_string()),
        ..recipe.clone()
    }
}

/// `version` with its number at `place` (from 0) one higher: `0.40.25` at 2 is `0.40.26`.
pub(super) fn bumped(version: &str, place: usize) -> String {
    let mut text = String::new();
    let mut numbers = 0;
    let mut rest = version;
    while let Some(first) = rest.chars().next() {
        let digits = first.is_ascii_digit();
        let end = (rest.find(|next: char| next.is_ascii_digit() != digits)).unwrap_or(rest.len());
        let (run, after) = rest.split_at(end);
        if digits {
            let number: u64 = run.parse().expect("a number");
            let higher = if numbers == place { number + 1 } else { number };
            write!(text, "{higher}").expect("a String takes text");
            numbers += 1;
        } else {
            text.push_str(run);
        }
        rest = after;
    }
    text
}

/// `version` with its last number one higher: `0.40.25` is `0.40.26`.
pub(super) fn patched(version: &str) -> String {
    let numbers = (version.char_indices())
        .filter(|(at, character)| {
            character.is_ascii_digit()
                && !version[..*at].ends_with(|before: char| before.is_ascii_digit())
        })
        .count();
    bumped(version, numbers - 1)
}
