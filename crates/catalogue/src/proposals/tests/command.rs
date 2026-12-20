use std::{collections::BTreeMap, fs, path::Path};

use super::{Fake, crate_folder, entry, patched, shipped};
use crate::{
    file::bare,
    proposals::{CommandError, Options, Request, list, write},
};

const TODAY: &str = "2026-12-21";
const ENTRIES: [&str; 3] = ["ollama", "radarr", "immich"];

/// A catalogue folder of three shipped entries, with Immich held at its version.
fn catalogue(folder: &Path) {
    for id in ENTRIES {
        let from = crate_folder().join("entries").join(id);
        let to = folder.join("entries").join(id);
        fs::create_dir_all(&to).expect("a folder");
        for file in fs::read_dir(&from).expect("the entry folder") {
            let file = file.expect("a file");
            fs::copy(file.path(), to.join(file.file_name())).expect("a copy");
        }
    }
    fs::create_dir_all(folder.join("linuxserver")).expect("a folder");
    fs::copy(
        crate_folder().join("linuxserver/pins.json"),
        folder.join("linuxserver/pins.json"),
    )
    .expect("a copy");
    let version = entry(&shipped("immich")).version;
    let holds = format!(
        r#"{{"holds": [{{"entry": "immich", "version": "{version}", "reason": "A person reads the release."}}]}}"#
    );
    fs::write(folder.join("holds.json"), holds).expect("the hold list");
}

/// A newer patch version of each image of each entry.
fn registry() -> Fake {
    let mut registry = Fake::default();
    for id in ENTRIES {
        let recipe = shipped(id);
        registry.release(&recipe, &patched(bare(&entry(&recipe).version)));
    }
    registry
}

/// Each file below `folder` and its bytes.
fn files(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(next) = folders.pop() {
        for file in fs::read_dir(&next).expect("a folder") {
            let path = file.expect("a file").path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let name = path
                    .strip_prefix(folder)
                    .expect("below")
                    .display()
                    .to_string();
                found.insert(name, fs::read(&path).expect("readable"));
            }
        }
    }
    found
}

fn changed(before: &BTreeMap<String, Vec<u8>>, after: &BTreeMap<String, Vec<u8>>) -> Vec<String> {
    (after.iter())
        .filter(|(name, bytes)| before.get(*name) != Some(*bytes))
        .map(|(name, _)| name.clone())
        .collect()
}

#[test]
fn h318_a_list_writes_nothing_and_says_which_entry_a_hold_keeps() {
    let folder = tempfile::tempdir().expect("a folder");
    catalogue(folder.path());
    let before = files(folder.path());
    let report = list(folder.path(), Request::default(), &mut registry()).expect("a report");
    let proposed: Vec<&str> = report
        .proposed
        .iter()
        .map(|proposal| proposal.entry.as_str())
        .collect();
    assert_eq!(proposed, ["ollama", "radarr"]);
    let held: Vec<&str> = report.held.iter().map(|hold| hold.entry.as_str()).collect();
    assert_eq!(held, ["immich"]);
    assert_eq!(files(folder.path()), before);
}

#[test]
fn h318_a_write_changes_one_entry_folder_and_pins_json() {
    let folder = tempfile::tempdir().expect("a folder");
    catalogue(folder.path());
    let before = files(folder.path());
    let request = Request {
        entry: Some("radarr"),
        options: Options::default(),
    };
    let written = write(folder.path(), request, &mut registry(), TODAY).expect("a write");
    let wrote = [
        "entries/radarr/compose.yaml",
        "entries/radarr/entry.json",
        "linuxserver/pins.json",
    ];
    assert_eq!(changed(&before, &files(folder.path())), wrote);
    let mut named = written.files.clone();
    named.sort();
    assert_eq!(named, wrote);
    let request = Request {
        entry: Some("ollama"),
        options: Options::default(),
    };
    let written = write(folder.path(), request, &mut registry(), TODAY).expect("a write");
    assert!(
        written
            .files
            .iter()
            .all(|file| file.starts_with("entries/ollama/"))
    );
    assert!(written.version_notes.contains(&written.proposal.to));
}

#[test]
fn h318_a_write_of_a_held_entry_or_of_no_named_entry_writes_nothing() {
    let folder = tempfile::tempdir().expect("a folder");
    catalogue(folder.path());
    let before = files(folder.path());
    let held = Request {
        entry: Some("immich"),
        options: Options { major: true },
    };
    let refused = write(folder.path(), held, &mut registry(), TODAY);
    assert!(matches!(refused, Err(CommandError::NotProposed { .. })));
    let each = write(folder.path(), Request::default(), &mut registry(), TODAY);
    assert!(
        matches!(each, Err(CommandError::NoEntryNamed)),
        "never several entries in one write"
    );
    fs::write(
        folder.path().join("holds.json"),
        r#"{"holds": [{"entry": "immich, ollama"}]}"#,
    )
    .expect("a list");
    let typed = list(folder.path(), Request::default(), &mut registry());
    assert!(matches!(typed, Err(CommandError::Holds(_))));
    let mut unchanged = files(folder.path());
    unchanged.insert("holds.json".to_owned(), before["holds.json"].clone());
    assert_eq!(unchanged, before);
}
