use super::{NOW, SAME, Server, shown};
use crate::{Error, Request, answer::answer, folders::files::enter, request::Kind};
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::{ffi::OsStrExt as _, fs::symlink},
    path::PathBuf,
};
use uuid::Uuid;

/// Films, the place of its files, and a directory beside the folders with one file.
fn films(server: &mut Server) -> (Uuid, PathBuf, PathBuf) {
    let id = server.films();
    let outside = server.place.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("keep"), "keep").unwrap();
    (id, server.folders.files(id), outside)
}

fn list(server: &mut Server, id: Uuid, path: &str, after: Option<&str>) -> Value {
    let request = Request::ListFiles {
        id,
        path: path.into(),
        after: after.map(Into::into),
    };
    answer(&mut server.folders, request, None).unwrap()
}

fn names(page: &Value) -> Vec<&str> {
    let entries = page["entries"].as_array().unwrap().iter();
    entries
        .map(|entry| entry["name"].as_str().unwrap())
        .collect()
}

#[test]
fn a_listing_shows_folders_first_and_never_what_a_link_points_to() {
    let mut server = Server::new();
    let (id, files, outside) = films(&mut server);
    fs::create_dir(files.join("z")).unwrap();
    fs::create_dir(files.join(".anima-staging")).unwrap();
    symlink(outside.join("keep"), files.join("link")).unwrap();
    fs::write(files.join(std::ffi::OsStr::from_bytes(b"\xff")), "").unwrap();
    let time = fs::File::options().write(true).open(files.join("a.mkv"));
    let changed = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(7);
    time.unwrap().set_modified(changed).unwrap();

    let page = list(&mut server, id, "", None);
    assert_eq!(names(&page), ["z", "a.mkv", "link"]);
    let expected = json!({ "name": "a.mkv", "kind": "file", "bytes": 3, "changedAt": 7 });
    assert_eq!(page["entries"][1], expected);
    let kinds = [0, 2].map(|at| (&page["entries"][at]["kind"], &page["entries"][at]["bytes"]));
    assert_eq!(
        kinds,
        [
            (&json!("folder"), &Value::Null),
            (&json!("other"), &Value::Null)
        ]
    );
    assert_eq!(page["next"], Value::Null);
    assert_eq!(
        (&page["unreadable"], &page["hidden"]),
        (&json!(1), &json!(1))
    );
}

#[test]
fn only_a_listing_goes_on_during_maintenance() {
    let (id, path) = (Uuid::now_v7(), String::from("a"));
    assert!(!Request::MakeDirectory { id, path }.only_reads());
    let (path, after) = (String::new(), None);
    assert!(Request::ListFiles { id, path, after }.only_reads());
}

#[test]
fn the_pages_of_a_large_directory_hold_each_name_once() {
    let mut server = Server::new();
    let (id, files, _) = films(&mut server);
    fs::create_dir(files.join("many")).unwrap();
    let mut expected: Vec<_> = (0..250).map(|number| format!("d{number:03}")).collect();
    for name in &expected {
        fs::create_dir(files.join("many").join(name)).unwrap();
    }
    let plain: Vec<_> = (0..250).map(|number| format!("a{number:03}")).collect();
    for name in &plain {
        fs::write(files.join("many").join(name), "").unwrap();
    }
    expected.extend(plain);

    let (mut found, mut lengths, mut after) = (Vec::new(), Vec::new(), None);
    loop {
        let page = list(&mut server, id, "many", after.as_deref());
        lengths.push(names(&page).len());
        found.extend(names(&page).into_iter().map(str::to_owned));
        after = page["next"].as_str().map(str::to_owned);
        if after.is_none() {
            break;
        }
    }
    assert_eq!(lengths, [200, 200, 100]);
    assert_eq!(found, expected);
    let answer = server.folders.list_files(id, "many", Some("d001"));
    assert!(matches!(answer, Err(Error::BadRequest(_))));
}

#[test]
fn a_path_never_leaves_the_folder() {
    let mut server = Server::new();
    let (id, files, outside) = films(&mut server);
    symlink(&outside, files.join("out")).unwrap();
    fs::create_dir(files.join("in")).unwrap();
    symlink("in", files.join("near")).unwrap();
    let long = "n".repeat(256);
    let deep = vec!["d"; 3000].join("/");
    let refused = [
        "..",
        "../outside",
        "in/../in",
        ".",
        "in/.",
        "/",
        "/etc",
        "in/",
        "in//x",
        "in\0",
        &long,
        &deep,
        ".anima-x",
        "in/.anima-x",
        "out",
        "out/keep",
        "near",
        "near/x",
    ];
    for path in refused {
        let answer = server.folders.list_files(id, path, None);
        assert!(matches!(answer, Err(Error::BadPath(_))), "{path:?}");
        // As the parent of a new directory, and on both sides of a move.
        let inside = format!("{path}/new");
        let answers = [
            server.folders.make_directory(id, &inside),
            server.folders.move_file(id, &inside, "moved"),
            server.folders.move_file(id, "a.mkv", &inside),
            server
                .folders
                .remove_file(id, &inside, shown(Kind::File, "new")),
        ];
        for answer in answers {
            assert!(matches!(answer, Err(Error::BadPath(_))), "{inside:?}");
        }
    }
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 1);
    assert!(files.join("a.mkv").exists());
}

/// The words of a path are checked first, so only this shows that the kernel refuses too.
#[test]
fn an_open_directory_leads_only_down_and_to_no_other_drive() {
    let place = tempfile::tempdir().unwrap();
    fs::create_dir(place.path().join("in")).unwrap();
    let inside = fs::File::open(place.path().join("in")).unwrap();
    assert!(matches!(enter(&inside, ".."), Err(Error::BadPath(_))));
    let root = fs::File::open("/").unwrap();
    assert!(matches!(enter(&root, "proc"), Err(Error::BadPath(_))));
}

#[test]
fn a_missing_name_and_a_file_are_told_apart() {
    let mut server = Server::new();
    let (id, _, _) = films(&mut server);
    let code = |path| {
        server
            .folders
            .list_files(id, path, None)
            .unwrap_err()
            .code()
    };
    assert_eq!(code("a.mkv"), "not_a_folder");
    assert_eq!(code("a.mkv/x"), "not_a_folder");
    assert_eq!(code("gone"), "not_found");
}

#[test]
fn a_folder_in_removed_answers_no_request_for_its_files() {
    let mut server = Server::new();
    let (id, files, _) = films(&mut server);
    server.folders.remove(id, "Films", NOW).unwrap();
    let listed = server.folders.list_files(id, "", None).map(|_| ());
    let answers = [
        listed,
        server.folders.make_directory(id, "new"),
        server.folders.move_file(id, "a.mkv", "b.mkv"),
        server
            .folders
            .remove_file(id, "a.mkv", shown(Kind::File, "a.mkv")),
    ];
    for answer in answers {
        assert!(matches!(answer, Err(Error::InUse(_))));
    }
    assert!(files.join("a.mkv").exists() && !files.join("new").exists());
}

#[test]
fn a_new_directory_gets_the_access_of_the_folder_or_does_not_stay() {
    let mut server = Server::new();
    let (id, files, _) = films(&mut server);
    server.folders.make_directory(id, "Season 1").unwrap();
    server
        .folders
        .make_directory(id, "Season 1/Extras")
        .unwrap();
    let made = fs::canonicalize(files.join("Season 1/Extras")).unwrap();
    assert_eq!(server.drive.shared.borrow().last(), Some(&(made, false)));

    // A folder of an earlier version gets it when the broker starts, also in Removed.
    let top = (fs::canonicalize(&files).unwrap(), true);
    assert_eq!(server.drive.shared.take()[0], top);
    server.folders.remove(id, "Films", NOW).unwrap();
    assert_eq!(server.folders.settle(), SAME);
    assert_eq!(server.drive.shared.take(), [top]);
    server.folders.undelete(id).unwrap();

    let taken = server.folders.make_directory(id, "a.mkv");
    assert_eq!(taken.unwrap_err().code(), "name_taken");
    assert!(matches!(
        server.folders.make_directory(id, ""),
        Err(Error::BadPath(_))
    ));
    server.drive.fails.set("share");
    server.folders.make_directory(id, "Season 2").unwrap_err();
    assert!(!files.join("Season 2").exists());
}

#[test]
fn a_move_replaces_nothing_and_keeps_links_as_they_are() {
    let mut server = Server::new();
    let (id, files, outside) = films(&mut server);
    fs::create_dir_all(files.join("in/deeper")).unwrap();
    fs::write(files.join("in/b.mkv"), "two").unwrap();
    symlink(outside.join("keep"), files.join("link")).unwrap();
    for (from, to) in [("a.mkv", "in/b.mkv"), ("a.mkv", "link"), ("in", "in")] {
        let answer = server.folders.move_file(id, from, to);
        assert_eq!(answer.unwrap_err().code(), "name_taken", "{from} {to}");
    }
    assert_eq!(fs::read(files.join("in/b.mkv")).unwrap(), b"two");
    assert_eq!(fs::read(outside.join("keep")).unwrap(), b"keep");
    for (from, to) in [("in", "in/deeper/in"), ("", "x"), ("in", "")] {
        let answer = server.folders.move_file(id, from, to);
        assert!(matches!(answer, Err(Error::BadPath(_))), "{from} {to}");
    }
    server.folders.move_file(id, "link", "in/link").unwrap();
    server.folders.move_file(id, "in", "out").unwrap();
    server.folders.move_file(id, "a.mkv", "out/a.mkv").unwrap();
    assert!(files.join("out/a.mkv").exists() && files.join("out/deeper").exists());
    assert_eq!(
        fs::read_link(files.join("out/link")).unwrap(),
        outside.join("keep")
    );
}
