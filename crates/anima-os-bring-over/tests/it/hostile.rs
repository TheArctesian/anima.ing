//! A source that changes under the copy to lead it elsewhere.
use std::{cell::Cell, fs, os::unix::fs::symlink, path::Path};

use anima_os_bring_over::{
    Error,
    engine::{Amount, folder},
};
use rustix::io::Errno;
use serde_json::json;

use crate::{
    engine::{Pass, open},
    world::{NO_NAMES, World, request},
};

#[test]
fn a_folder_that_turns_into_a_link_is_not_followed() {
    let pass = Pass::new();
    let secret = tempfile::tempdir().unwrap();
    fs::write(secret.path().join("key"), "SECRET").unwrap();
    for name in ["a", "b"] {
        fs::create_dir(pass.source(name)).unwrap();
        fs::write(pass.source(&format!("{name}/key")), "plain").unwrap();
    }
    let turned = Cell::new(false);
    let turn = |_: Amount| {
        if !turned.replace(true) {
            for name in ["a", "b"] {
                fs::rename(pass.source(name), pass.source(&format!("{name}-old"))).unwrap();
                symlink(secret.path(), pass.source(name)).unwrap();
            }
        }
        Ok(())
    };
    // The walk may see the link, or a name that is gone. Both are fine.
    let _ = pass.copy(&mut { turn });
    for name in ["0/a/key", "0/b/key", "0/a-old/key", "0/b-old/key"] {
        if let Ok(text) = fs::read_to_string(pass.staged(name)) {
            assert_eq!(text, "plain", "{name}");
        }
    }
}

#[test]
fn a_chosen_link_is_refused_also_in_the_middle_of_a_path() {
    let world = World::new();
    world.write("outside/deep/key", "SECRET");
    world.write("source/share/real/file", "x");
    symlink(world.path("outside"), world.path("source/share/out")).unwrap();
    // A link is no folder, and a path through one leads outside.
    for (path, code) in [("share/out", "not_found"), ("share/out/deep", "bad_path")] {
        let job = world.start(&[path]);
        world.run(job);
        assert_eq!((&*world.state(job), &*world.error(job)), ("failed", code));
        let mut look = request(&["share"]);
        look = json!({ "source": look["source"], "path": path });
        assert_eq!(world.ask("browse", &look).unwrap_err().code(), code);
    }
    assert_eq!(world.shared(), NO_NAMES);
}

#[test]
fn a_path_is_followed_through_no_link_no_mount_and_not_upwards() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("real/deep")).unwrap();
    symlink("real", root.path().join("inside")).unwrap();
    let refused = |above: &Path, path: &str| folder(open(above), path).err();
    assert_eq!(refused(root.path(), "real/deep"), None);
    assert_eq!(refused(root.path(), "inside/deep"), Some(Errno::LOOP));
    assert_eq!(
        refused(&root.path().join("real"), "../real"),
        Some(Errno::XDEV)
    );
    assert_eq!(refused(Path::new("/"), "proc"), Some(Errno::XDEV));
}

#[test]
fn a_part_that_was_left_out_and_got_a_new_name_is_not_copied() {
    let world = World::new();
    world.write("source/share/photos/private/letter", "x");
    let mut request = request(&["share/photos"]);
    request["items"][0]["skip"] = json!(["share/photos/private"]);
    let job = world.ask("start", &request).unwrap()["job"].clone();
    let job = job.as_str().unwrap().parse().unwrap();
    fs::rename(
        world.path("source/share/photos/private"),
        world.path("source/share/photos/Private"),
    )
    .unwrap();
    world.run(job);
    assert_eq!(
        (&*world.state(job), &*world.error(job)),
        ("failed", "not_found")
    );
}

#[test]
fn what_the_check_did_not_show_does_not_stay_behind_in_silence() {
    let world = World::new();
    world.write("source/share/photos/a", "x");
    let job = world.approved(&["share/photos"]);
    symlink("/etc", world.path("source/share/photos/new-link")).unwrap();
    world.run(job);
    assert_eq!(
        (&*world.state(job), &*world.error(job)),
        ("interrupted", Error::SourceChanged.code())
    );
    assert!(!world.shared().contains(&"photos".to_owned()));
}
