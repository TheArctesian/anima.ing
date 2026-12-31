use super::{page, shown_time};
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
    assert_eq!(answer.unwrap_err().code(), "too_many");
}

#[test]
fn a_time_that_no_page_can_show_is_unknown() {
    let shown = [-1, 0, 8_640_000_000_000, 8_640_000_000_001, i64::MAX].map(shown_time);
    assert_eq!(shown, [None, Some(0), Some(8_640_000_000_000), None, None]);
}
