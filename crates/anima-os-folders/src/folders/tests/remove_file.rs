use super::{SAME, Server};
use crate::Error;
use std::{
    fs,
    os::unix::fs::{PermissionsExt as _, symlink},
    path::Path,
};

fn outside(server: &Server) -> std::path::PathBuf {
    let outside = server.place.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("keep"), "keep").unwrap();
    outside
}

fn count(directory: &Path) -> usize {
    fs::read_dir(directory).unwrap().count()
}

#[test]
fn only_a_typed_name_erases_and_never_the_whole_folder() {
    let mut server = Server::new();
    let id = server.films();
    let files = server.folders.files(id);
    fs::create_dir(files.join("in")).unwrap();
    fs::write(files.join("in/b.mkv"), "two").unwrap();
    for (path, typed) in [
        ("a.mkv", ""),
        ("a.mkv", "A.mkv"),
        ("in/b.mkv", "in/b.mkv"),
        ("in", "Films"),
    ] {
        let answer = server.folders.remove_file(id, path, typed);
        assert!(matches!(answer, Err(Error::NotConfirmed)), "{path}");
    }
    let whole = server.folders.remove_file(id, "", "");
    assert!(matches!(whole, Err(Error::BadPath(_))));
    assert_eq!((count(&files), count(&files.join("in"))), (2, 1));
    server.folders.remove_file(id, "in/b.mkv", "b.mkv").unwrap();
    assert_eq!((count(&files), count(&files.join("in"))), (2, 0));
    let gone = server.folders.remove_file(id, "in/b.mkv", "b.mkv");
    assert_eq!(gone.unwrap_err().code(), "not_found");
}

#[test]
fn a_link_is_erased_and_not_what_it_points_to() {
    let mut server = Server::new();
    let id = server.films();
    let (files, outside) = (server.folders.files(id), outside(&server));
    symlink(&outside, files.join("link")).unwrap();
    server.folders.remove_file(id, "link", "link").unwrap();
    assert!(files.join("link").symlink_metadata().is_err());

    fs::create_dir_all(files.join("tree/in")).unwrap();
    symlink(&outside, files.join("tree/in/directory")).unwrap();
    symlink(outside.join("keep"), files.join("tree/file")).unwrap();
    symlink(&files, files.join("tree/up")).unwrap();
    server.folders.remove_file(id, "tree", "tree").unwrap();
    assert!(!files.join("tree").exists());
    assert!(files.join("a.mkv").exists() && outside.join("keep").exists());
}

#[test]
fn a_very_deep_and_wide_tree_is_erased_whole() {
    let mut server = Server::new();
    let id = server.films();
    let files = server.folders.files(id);
    let deep = (0..1000).fold(files.join("tree"), |path, _| path.join("d"));
    fs::create_dir_all(&deep).unwrap();
    fs::write(deep.join("last"), "").unwrap();
    for number in 0..2000 {
        fs::write(files.join(format!("tree/d/{number}")), "").unwrap();
    }
    fs::set_permissions(&deep, fs::Permissions::from_mode(0o500)).unwrap();
    server.folders.remove_file(id, "tree", "tree").unwrap();
    assert_eq!(count(&files), 1);
}

#[test]
fn volumes_that_an_application_made_go_with_their_directory_only() {
    let mut server = Server::new();
    let id = server.films();
    let (files, outside) = (server.folders.files(id), outside(&server));
    fs::create_dir(files.join("tree")).unwrap();
    for volume in ["tree/one", "tree/one/two", "whole", "other"] {
        server.drive.nest(&files.join(volume));
        symlink(&outside, files.join(volume).join("link")).unwrap();
    }
    server.drive.lock(&files.join("tree/one"));
    server.drive.lock(&files.join("whole"));
    server.folders.remove_file(id, "tree", "tree").unwrap();
    server.folders.remove_file(id, "whole", "whole").unwrap();
    assert!(!files.join("tree").exists() && !files.join("whole").exists());
    assert!(files.join("other/link").exists() && outside.join("keep").exists());
    server.drive.nest(&files.join("other/in"));
    server.drive.fails.set("delete");
    server
        .folders
        .remove_file(id, "other", "other")
        .unwrap_err();
    server.drive.fails.set("");
    fs::create_dir(files.join("other")).unwrap();
    server.folders.remove_file(id, "other", "other").unwrap();
    assert_eq!(server.folders.differences(), SAME);
}
