//! Tasks H317 and H320: the update that the catalogue offers an installed application, its
//! skip, the entry that left the catalogue, the notes that the update crosses and the change of
//! the recipe files.

use catalogue::entry::VersionNote;
use chrono::Utc;
use uuid::Uuid;

use super::{Installed, Skipped, State, notes_between, offer, unified};
use crate::{
    ids::DeviceId,
    work::catalogue::{Listed, entry, files_of},
};

/// A copy of a shipped entry that a test may change.
fn shipped(id: &str) -> Listed {
    entry(id).expect("listed").clone()
}

fn installed_of(listed: &Listed) -> Installed {
    let device = DeviceId::from(Uuid::nil());
    Installed::of(listed, None, (Uuid::now_v7(), device), Utc::now())
}

fn note(version: &str) -> VersionNote {
    VersionNote {
        version: version.to_owned(),
        note: format!("Notes of {version}."),
    }
}

fn versions(notes: &[&VersionNote]) -> Vec<String> {
    notes.iter().map(|note| note.version.clone()).collect()
}

#[test]
fn h317_an_update_is_offered_for_a_higher_revision_or_another_version() {
    let mut listed = shipped("qdrant");
    let installed = installed_of(&listed);
    assert_eq!(offer(&installed, Some(&listed), &[]), State::UpToDate);
    listed.entry.anima.revision = installed.revision + 1;
    assert_eq!(offer(&installed, Some(&listed), &[]), State::Update);
    let mut other = shipped("qdrant");
    other.entry.version = "1.99.0".to_owned();
    assert_eq!(offer(&installed, Some(&other), &[]), State::Update);
    let mut older = installed.clone();
    older.revision += 1;
    let current = shipped("qdrant");
    assert_eq!(
        offer(&older, Some(&current), &[]),
        State::UpToDate,
        "a lower revision of the same version is no update"
    );
}

#[test]
fn h317_a_skip_hides_the_update_until_another_version_or_revision() {
    let mut listed = shipped("qdrant");
    let installed = installed_of(&listed);
    listed.entry.version = "1.99.0".to_owned();
    let skip = [Skipped {
        version: "1.99.0",
        recipe_revision: &listed.revision,
    }];
    assert_eq!(offer(&installed, Some(&listed), &skip), State::Skipped);
    let mut newer = listed.clone();
    newer.entry.version = "1.100.0".to_owned();
    assert_eq!(offer(&installed, Some(&newer), &skip), State::Update);
    let mut changed = listed.clone();
    changed.revision = "b".repeat(64);
    assert_eq!(offer(&installed, Some(&changed), &skip), State::Update);
}

#[test]
fn h317_an_entry_that_left_the_catalogue_is_offered_no_update() {
    let installed = installed_of(&shipped("qdrant"));
    let skip = [Skipped {
        version: &installed.version,
        recipe_revision: &installed.recipe_revision,
    }];
    assert_eq!(offer(&installed, None, &[]), State::LeftCatalogue);
    assert_eq!(offer(&installed, None, &skip), State::LeftCatalogue);
}

#[test]
fn h320_the_notes_are_those_of_each_version_that_the_update_crosses() {
    let notes = ["1.4.0", "1.3.0", "1.2.0", "1.1.0"].map(note);
    let crossed = |installed, offered| versions(&notes_between(&notes, installed, offered));
    assert_eq!(crossed("1.2.0", "1.4.0"), ["1.4.0", "1.3.0"]);
    assert_eq!(crossed("1.1.0", "1.3.0"), ["1.3.0", "1.2.0"]);
    assert_eq!(
        crossed("1.2.5", "1.4.0"),
        ["1.4.0", "1.3.0"],
        "no note of 1.2.5"
    );
    assert_eq!(
        crossed("v1.2.0", "1.5.0"),
        ["1.4.0", "1.3.0"],
        "no note of 1.5.0"
    );
    assert_eq!(
        crossed("1.10.0", "1.11.0"),
        Vec::<String>::new(),
        "1.10 is after 1.4"
    );
    let none = Vec::<String>::new();
    assert_eq!(
        crossed("1.4.0", "1.4.0"),
        none,
        "a change of the recipe alone"
    );
    assert_eq!(versions(&notes_between(&[], "1.0", "2.0")), none);
}

#[test]
fn h320_the_diff_gives_each_changed_line_with_its_context() {
    let before = "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\n";
    let after = "a\nB\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl\n";
    let expected = "--- installed/compose.yaml\n+++ offered/compose.yaml\n\
        @@ -1,5 +1,5 @@\n a\n-b\n+B\n c\n d\n e\n\
        @@ -9,3 +9,4 @@\n i\n j\n k\n+l\n";
    let names = ("installed/compose.yaml", "offered/compose.yaml");
    assert_eq!(unified(before, after, names), expected);
    assert_eq!(unified(before, before, names), "");
    let removed = unified("a\nb\n", "", names);
    assert!(removed.ends_with("@@ -1,2 +0,0 @@\n-a\n-b\n"), "{removed}");
    let added = unified("", "a\n", names);
    assert!(added.ends_with("@@ -0,0 +1 @@\n+a\n"), "{added}");
}

#[test]
fn h320_the_recorded_recipe_holds_no_value_of_the_environment_file() {
    let listed = shipped("qdrant");
    let installed = installed_of(&listed);
    assert_eq!(installed.recipe.compose, listed.compose);
    assert_eq!(installed.recipe.example, listed.environment);
    let (_, environment) = files_of(&listed, None).expect("random bytes");
    let value = (environment.lines())
        .find_map(|line| line.strip_prefix("QDRANT_API_KEY="))
        .expect("a generated value");
    assert_eq!(value.len(), 64);
    let mut changed = listed.clone();
    changed.environment.push_str("# A new comment.\n");
    let diff = unified(&installed.recipe.example, &changed.environment, ("a", "b"));
    assert!(diff.contains("+# A new comment."), "{diff}");
    assert!(!diff.contains(value) && !installed.recipe.example.contains(value));
}
