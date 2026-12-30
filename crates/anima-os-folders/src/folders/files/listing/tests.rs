use super::page;
use crate::Error;
use std::{fs, os::fd::OwnedFd};

#[test]
fn a_directory_with_too_many_names_is_refused_whole() {
    let place = tempfile::tempdir().unwrap();
    for name in ["a", "b", "c"] {
        fs::write(place.path().join(name), "").unwrap();
    }
    let directory: OwnedFd = fs::File::open(place.path()).unwrap().into();
    // Each directory names itself and its parent too.
    assert_eq!(page(&directory, None, 5).unwrap().entries.len(), 3);
    let answer = page(&directory, None, 4);
    assert!(matches!(answer, Err(Error::BadRequest(_))));
}
