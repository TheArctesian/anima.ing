use std::{fs, process::Command};

use super::{MAX_BYTES, read};

#[test]
fn only_a_file_of_a_good_size_is_read() {
    let place = tempfile::tempdir().unwrap();
    let path = place.path().join("keys");
    let most = usize::try_from(MAX_BYTES).unwrap();
    fs::write(&path, "a".repeat(most)).unwrap();
    assert_eq!(read(&path).unwrap().len(), most);
    fs::write(&path, "a".repeat(most + 1)).unwrap();
    assert!(read(&path).is_none());
    fs::remove_file(&path).unwrap();
    assert!(read(&path).is_none());
    // An empty pipe is not an empty file.
    assert!(
        Command::new("mkfifo")
            .arg(&path)
            .status()
            .unwrap()
            .success()
    );
    assert!(read(&path).is_none());
}
