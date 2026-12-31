//! A folder made from a restore point that was made during a copy into the folder.
use super::{NOW, SAME, Server};
use crate::{
    Error,
    folders::{PointOf, differences::Difference, nested::NESTED},
    record::PointKind,
};
use std::{fs, os::unix::fs::symlink, path::Path};
use uuid::Uuid;

fn names(directory: &Path) -> Vec<String> {
    let entries = fs::read_dir(directory).unwrap();
    let names = entries.map(|entry| entry.unwrap().file_name().into_string().unwrap());
    let mut names: Vec<_> = names.collect();
    names.sort();
    names
}

/// Films with a copy that is not complete, and a point of that moment.
fn during_a_copy(server: &mut Server) -> PointOf {
    let id = server.films();
    let files = server.folders.files(id);
    let outside = server.place.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("keep"), "").unwrap();
    fs::create_dir_all(files.join(".anima-bring-1/in")).unwrap();
    fs::write(files.join(".anima-bring-1/in/part"), "").unwrap();
    symlink(&outside, files.join(".anima-bring-1/in/link")).unwrap();
    fs::write(files.join(".anima-bring-2"), "").unwrap();
    fs::create_dir(files.join(".anima-other")).unwrap();
    fs::create_dir_all(files.join("in/.anima-bring-3")).unwrap();
    symlink(&outside, files.join(".anima-bring-link")).unwrap();
    let point = server.folders.add_point(id, PointKind::Manual, NOW);
    PointOf {
        folder: id,
        point: point.unwrap(),
    }
}

fn restored(server: &mut Server, from: PointOf) -> Result<Uuid, Error> {
    server.folders.restore_point(from, "Old".into(), NOW)
}

#[test]
fn a_copy_that_was_not_complete_is_not_in_the_new_folder() {
    let mut server = Server::new();
    let from = during_a_copy(&mut server);
    let point = server.folders.point_path(from.folder, from.point);
    let before = names(&point);
    let new = restored(&mut server, from).unwrap();
    let files = server.folders.files(new);
    assert_eq!(names(&files), [".anima-other", "a.mkv", "in"]);
    assert_eq!(names(&files.join("in")), [".anima-bring-3"]);
    assert_eq!(names(&point), before);
    assert_eq!(names(&server.place.path().join("outside")), ["keep"]);
    assert_eq!(server.folders.differences(), SAME);
}

#[test]
fn a_restore_that_fails_leaves_nothing_behind() {
    for step in ["snapshot", "move", "share"] {
        let mut server = Server::new();
        let from = during_a_copy(&mut server);
        server.drive.fails.set(step);
        restored(&mut server, from).unwrap_err();
        server.restart();
        assert_eq!(
            (server.entries(), server.folders.differences().len()),
            (1, 0),
            "{step}"
        );
    }
}

#[test]
fn a_stop_before_the_copy_is_clean_shows_no_files_and_the_folder_can_go() {
    let mut server = Server::new();
    let from = during_a_copy(&mut server);
    let new = restored(&mut server, from).unwrap();
    let apart = server.folders.directory(new).join(NESTED);
    fs::create_dir(&apart).unwrap();
    fs::rename(server.folders.files(new), apart.join("half")).unwrap();
    server.restart();
    assert_eq!(server.folders.settle(), SAME);
    let listed = server.folders.list_files(new, "", None);
    assert!(matches!(listed, Err(Error::Missing)));
    let missing = Difference::MissingFiles { folder: new };
    assert_eq!(server.folders.differences()[0], missing);
    server.folders.remove(new, "Old", NOW).unwrap();
    server.folders.purge(new, "Old").unwrap();
    assert_eq!(
        (server.entries(), server.folders.differences().len()),
        (1, 0)
    );
}

#[test]
fn a_stop_after_the_copy_is_clean_is_settled_at_the_start() {
    let mut server = Server::new();
    let from = during_a_copy(&mut server);
    let new = restored(&mut server, from).unwrap();
    fs::create_dir(server.folders.directory(new).join(NESTED)).unwrap();
    server.restart();
    assert_eq!(server.folders.settle(), SAME);
    assert_eq!(server.folders.differences(), SAME);
}

#[test]
fn the_copy_is_clean_before_it_comes_to_its_place() {
    let mut server = Server::new();
    let from = during_a_copy(&mut server);
    let new = Uuid::now_v7();
    let directory = server.folders.directory(new);
    fs::create_dir(&directory).unwrap();
    server.drive.fails.set("move");
    let point = server.folders.point_path(from.folder, from.point);
    server.folders.copy_point(new, &point).unwrap_err();
    assert_eq!(names(&directory), [NESTED]);
    let copy = fs::read_dir(directory.join(NESTED)).unwrap().next();
    let copy = copy.unwrap().unwrap().path();
    assert_eq!(names(&copy), [".anima-other", "a.mkv", "in"]);
}
