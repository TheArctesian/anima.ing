use super::{SAME, Server, shown};
use crate::{
    Error,
    folders::differences::Difference,
    request::Kind::{self, File, Folder, Other},
};
use std::{
    fs,
    os::unix::fs::{PermissionsExt as _, symlink},
    path::Path,
    time::Duration,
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
    for (path, kind, typed) in [
        ("a.mkv", File, ""),
        ("a.mkv", File, "A.mkv"),
        ("in/b.mkv", File, "in/b.mkv"),
        ("in", Folder, "Films"),
    ] {
        let answer = server.folders.remove_file(id, path, shown(kind, typed));
        assert!(matches!(answer, Err(Error::NotConfirmed)), "{path}");
    }
    let whole = server.folders.remove_file(id, "", shown(Folder, ""));
    assert!(matches!(whole, Err(Error::BadPath(_))));
    assert_eq!((count(&files), count(&files.join("in"))), (2, 1));
    server
        .folders
        .remove_file(id, "in/b.mkv", shown(File, "b.mkv"))
        .unwrap();
    assert_eq!((count(&files), count(&files.join("in"))), (2, 0));
    let gone = server
        .folders
        .remove_file(id, "in/b.mkv", shown(File, "b.mkv"));
    assert_eq!(gone.unwrap_err().code(), "not_found");
}

#[test]
fn a_link_is_erased_and_not_what_it_points_to() {
    let mut server = Server::new();
    let id = server.films();
    let (files, outside) = (server.folders.files(id), outside(&server));
    symlink(&outside, files.join("link")).unwrap();
    server
        .folders
        .remove_file(id, "link", shown(Other, "link"))
        .unwrap();
    assert!(files.join("link").symlink_metadata().is_err());

    fs::create_dir_all(files.join("tree/in")).unwrap();
    symlink(&outside, files.join("tree/in/directory")).unwrap();
    symlink(outside.join("keep"), files.join("tree/file")).unwrap();
    symlink(&files, files.join("tree/up")).unwrap();
    server
        .folders
        .remove_file(id, "tree", shown(Folder, "tree"))
        .unwrap();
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
    // The broker is root, which such a mode does not stop. The build of the package is not root.
    if rustix::process::geteuid().is_root() {
        fs::set_permissions(&deep, fs::Permissions::from_mode(0o500)).unwrap();
    }
    server
        .folders
        .remove_file(id, "tree", shown(Folder, "tree"))
        .unwrap();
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
    server
        .folders
        .remove_file(id, "tree", shown(Folder, "tree"))
        .unwrap();
    server
        .folders
        .remove_file(id, "whole", shown(Folder, "whole"))
        .unwrap();
    assert!(!files.join("tree").exists() && !files.join("whole").exists());
    assert!(files.join("other/link").exists() && outside.join("keep").exists());
    assert_eq!(
        server.folders.differences()[..],
        [Difference::NestedVolumes { folder: id }]
    );
}

#[test]
fn what_is_of_another_kind_now_stays() {
    let mut server = Server::new();
    let id = server.films();
    let files = server.folders.files(id);
    fs::create_dir(files.join("tree")).unwrap();
    fs::write(files.join("tree/keep"), "").unwrap();
    symlink("tree", files.join("link")).unwrap();
    let real = [("a.mkv", File), ("tree", Folder), ("link", Other)];
    for (name, kind) in real {
        for other in [File, Folder, Other]
            .into_iter()
            .filter(|other| *other != kind)
        {
            let answer = server.folders.remove_file(id, name, shown(other, name));
            assert!(matches!(answer, Err(Error::Changed)), "{name} {other:?}");
        }
    }
    assert_eq!((count(&files), count(&files.join("tree"))), (3, 1));
}

/// Volumes in a tree, one in another and both deep, with deep directories in and around them.
pub fn large(server: &Server, files: &Path, outside: &Path) {
    let deep = |from: &Path| (0..150).fold(from.to_owned(), |path, _| path.join("d"));
    let first = deep(&files.join("tree")).join("first");
    fs::create_dir_all(first.parent().unwrap()).unwrap();
    server.drive.nest(&first);
    let second = deep(&first).join("second");
    fs::create_dir_all(second.parent().unwrap()).unwrap();
    server.drive.nest(&second);
    fs::create_dir_all(deep(&second)).unwrap();
    for directory in [&first, &second, &deep(&second)] {
        fs::write(directory.join("file"), "").unwrap();
        symlink(outside, directory.join("link")).unwrap();
    }
    for volume in [&first, &second] {
        let inside = (0..150).scan(volume.clone(), |path, _| {
            path.push("d");
            Some(path.clone())
        });
        for directory in inside {
            fs::set_permissions(directory, fs::Permissions::from_mode(IN_A_VOLUME)).unwrap();
        }
        server.drive.lock(volume);
    }
}

/// The mode of the plain directories in the volumes of a large tree.
const IN_A_VOLUME: u32 = 0o711;

/// Btrfs moves no directory out of its volume, and the trial drive would.
fn left_its_volume(tree: &Path) -> bool {
    let mut entries = fs::read_dir(tree).unwrap();
    entries.any(|entry| {
        let mode = entry.unwrap().metadata().unwrap().permissions().mode();
        mode & 0o777 == IN_A_VOLUME
    })
}

#[test]
fn deep_volumes_in_a_tree_go_in_one_request() {
    let mut server = Server::new();
    let id = server.films();
    let (files, outside) = (server.folders.files(id), outside(&server));
    large(&server, &files, &outside);
    let answer = server
        .folders
        .remove_file(id, "tree", shown(Folder, "tree"));
    answer.unwrap();
    assert_eq!((count(&files), count(&outside)), (1, 1));
    assert_eq!(server.folders.differences(), SAME);
}

#[test]
fn someone_who_keeps_writing_cannot_keep_the_broker() {
    let mut server = Server::new();
    let id = server.films();
    let late = server.folders.files(id).join("tree/in/late");
    fs::create_dir_all(late.parent().unwrap()).unwrap();
    fs::write(&late, "").unwrap();
    let erase = || {
        server
            .folders
            .remove_file(id, "tree", shown(Folder, "tree"))
    };
    server.drive.late.set("late");
    assert_eq!(erase().unwrap_err().code(), "in_use");
    assert!(late.exists());
    server.drive.late.set("");
    erase().unwrap();
}

#[test]
fn an_erase_that_has_no_more_time_keeps_the_name_and_goes_on_later() {
    let mut server = Server::new();
    let id = server.films();
    let (files, outside) = (server.folders.files(id), outside(&server));
    large(&server, &files, &outside);
    let mut requests = 0;
    loop {
        if requests % 50 == 0 {
            server.restart();
            assert_eq!(server.folders.settle(), SAME);
        }
        server.folders.erase_time = Duration::ZERO;
        match server
            .folders
            .remove_file(id, "tree", shown(Kind::Folder, "tree"))
        {
            Err(Error::Unfinished) => assert!(!left_its_volume(&files.join("tree"))),
            answer => break answer.unwrap(),
        }
        requests += 1;
        assert!(requests < 5000);
    }
    assert!(requests > 400, "{requests}");
    assert_eq!((count(&files), count(&outside)), (1, 1));
    assert_eq!(server.folders.differences(), SAME);
}
