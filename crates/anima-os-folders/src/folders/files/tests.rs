use super::{Entry, erase};
use crate::{Error, budget::Budget, folders::trial::Trial, request::Kind};
use std::{fs, os::unix::fs::symlink, time::Duration};

/// What the erase meets when someone swaps the entry after its kind was looked at.
#[test]
fn a_swap_after_the_look_erases_no_tree_for_a_file_and_no_file_for_a_tree() {
    let place = tempfile::tempdir().unwrap();
    fs::create_dir(place.path().join("tree")).unwrap();
    fs::write(place.path().join("tree/keep"), "").unwrap();
    fs::write(place.path().join("file"), "").unwrap();
    symlink("tree", place.path().join("link")).unwrap();
    let answer = |name: &str, kind| {
        let entry = Entry {
            directory: fs::File::open(place.path()).unwrap().into(),
            name: std::ffi::CString::new(name).unwrap(),
        };
        let budget = Budget::new(Duration::from_mins(1));
        erase(&Trial::new(), &entry, kind, budget)
    };
    for (name, kind) in [
        ("tree", Kind::File),
        ("tree", Kind::Other),
        ("file", Kind::Folder),
    ] {
        assert!(matches!(answer(name, kind), Err(Error::Changed)), "{name}");
    }
    let link = answer("link", Kind::Folder);
    assert!(matches!(link, Err(Error::BadPath(_))));
    assert!(place.path().join("tree/keep").exists() && place.path().join("file").exists());
}
