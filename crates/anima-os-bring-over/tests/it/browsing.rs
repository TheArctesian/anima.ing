//! The look into a source before a job.
use std::{fs, os::unix::fs::symlink};

use anima_os_bring_over::Error;
use serde_json::json;

use crate::world::{NO_FILES, PASSWORD, World, request};

#[test]
fn a_look_shows_folders_and_saves_nothing() {
    let world = World::new();
    world.write("source/photos/2019/a", "x");
    world.write("source/photos/loose", "x");
    fs::create_dir(world.path("source/photos/2020")).unwrap();
    symlink("/etc", world.path("source/photos/etc")).unwrap();
    let source = request(&["x"])["source"].clone();
    let look = |path: &str| {
        let seen = world.ask("browse", &json!({ "source": source, "path": path }))?;
        let entries = seen["entries"].as_array().unwrap();
        let names = entries
            .iter()
            .map(|entry| entry["name"].as_str().unwrap().to_owned());
        Ok::<Vec<_>, Error>(names.collect())
    };
    assert_eq!(look("").unwrap(), ["films", "photos"]);
    assert_eq!(look("photos").unwrap(), ["2019", "2020"]);
    assert_eq!(look("photos/none").unwrap_err().code(), "not_found");
    assert_eq!(look("../shared").unwrap_err().code(), "bad_path");
    let first = json!({ "source": source, "path": "photos" });
    assert_eq!(
        world.ask("browse", &first).unwrap(),
        json!({ "entries": [
            { "name": "2019", "kind": "folder", "bytes": null },
            { "name": "2020", "kind": "folder", "bytes": null } ], "next": null, "unreadable": 0 })
    );
    assert_eq!(world.holds(PASSWORD), NO_FILES);
    assert_eq!(fs::read_dir(world.path("state")).unwrap().count(), 0);
}

#[test]
fn a_public_address_is_refused_before_a_connection() {
    let world = World::new();
    world.host.addresses.replace(vec!["8.8.8.8:445"]);
    let probe = world.ask("probe", &json!({ "address": "example.org" }));
    assert_eq!(probe, Err(Error::NotPrivate));
    let source = request(&["x"])["source"].clone();
    let look = world.ask("browse", &json!({ "source": source, "path": "" }));
    assert_eq!(look, Err(Error::NotPrivate));
}

#[test]
fn the_drives_are_listed_without_their_device() {
    let world = World::new();
    let seen = world.ask("sources", &json!({})).unwrap();
    assert_eq!(
        seen["drives"],
        json!([{ "id": "AA-BB", "name": "Blue stick", "filesystem": "ext4", "bytes": 64,
            "model": null, "usable": true, "reason": null }])
    );
}
