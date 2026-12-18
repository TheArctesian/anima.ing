//! The folder of the kept releases: the two highest versions of a target and each version that a
//! machine needs, and no trust in its files (ROL-007, ROL-008, ROL-017).

use super::wanted;
use super::{DAEMON, NO_NAME, fetched, host::Host, host::key, host::signed, names_in};
use crate::fleet::rollout::release::Shelf;

#[tokio::test]
async fn rol_008_the_hub_keeps_the_current_release_and_the_one_before_it() {
    let (key, public) = key();
    let releases = ["0.1.0", "0.2.0", "0.3.0"].map(|text| signed(&key, text, DAEMON));
    let host = Host::start(releases.to_vec()).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    for text in ["0.1.0", "0.2.0", "0.3.0"] {
        fetched(&host, text, &public, &shelf).await.unwrap();
    }
    shelf.prune(&[]).unwrap();
    assert_eq!(
        names_in(&root.path().join("linux-x86_64")),
        ["0.2.0", "0.3.0"]
    );
    let held: Vec<String> = shelf
        .held(&public)
        .unwrap()
        .iter()
        .map(|kept| kept.release.version.to_string())
        .collect();
    assert_eq!(held, ["0.3.0", "0.2.0"]);
}

#[tokio::test]
async fn rol_017_a_release_that_a_machine_goes_back_to_stays_below_the_two_highest() {
    let (key, public) = key();
    let releases = ["0.1.0", "0.2.0", "0.3.0"].map(|text| signed(&key, text, DAEMON));
    let host = Host::start(releases.to_vec()).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    for text in ["0.3.0", "0.2.0", "0.1.0"] {
        fetched(&host, text, &public, &shelf).await.unwrap();
    }
    shelf.prune(&[wanted("0.1.0")]).unwrap();
    assert_eq!(
        names_in(&root.path().join("linux-x86_64")),
        ["0.1.0", "0.2.0", "0.3.0"]
    );
    shelf.prune(&[]).unwrap();
    assert_eq!(
        names_in(&root.path().join("linux-x86_64")),
        ["0.2.0", "0.3.0"]
    );
}

#[tokio::test]
async fn rol_007_a_kept_file_that_changed_on_disk_is_removed_at_the_next_read() {
    let (key, public) = key();
    let host = Host::start(vec![signed(&key, "0.3.0", DAEMON)]).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    let kept = fetched(&host, "0.3.0", &public, &shelf).await.unwrap();
    let mut bytes = DAEMON.to_vec();
    bytes[0] ^= 1;
    std::fs::write(&kept.file, bytes).unwrap();
    assert_eq!(shelf.held(&public).unwrap(), []);
    assert_eq!(names_in(&root.path().join("linux-x86_64")), NO_NAME);
}

/// U11 final pass H4 (ROL-008, ROL-017): a release whose program file the hub cannot read stays,
/// and the check of the folder fails; only a release that its check refuses is removed.
#[tokio::test]
async fn rol_008_a_kept_file_that_cannot_be_read_stays_and_the_check_of_the_folder_fails() {
    let (key, public) = key();
    let host = Host::start(vec![signed(&key, "0.3.0", DAEMON)]).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    let kept = fetched(&host, "0.3.0", &public, &shelf).await.unwrap();
    std::fs::remove_file(&kept.file).unwrap();
    std::fs::create_dir(&kept.file).unwrap();
    assert!(shelf.held(&public).is_err());
    assert_eq!(names_in(&root.path().join("linux-x86_64")), ["0.3.0"]);
}

/// U11 final pass, review of H4 (ROL-007, ROL-008): under the lock of the folder a missing file is
/// a broken release, not a busy one: its folder is removed and the other releases stay held.
#[tokio::test]
async fn rol_008_a_release_whose_program_file_is_missing_is_removed() {
    let (key, public) = key();
    let releases = ["0.2.0", "0.3.0"].map(|text| signed(&key, text, DAEMON));
    let host = Host::start(releases.to_vec()).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    fetched(&host, "0.2.0", &public, &shelf).await.unwrap();
    let broken = fetched(&host, "0.3.0", &public, &shelf).await.unwrap();
    std::fs::remove_file(&broken.file).unwrap();
    let held: Vec<String> = shelf
        .held(&public)
        .unwrap()
        .iter()
        .map(|kept| kept.release.version.to_string())
        .collect();
    assert_eq!(held, ["0.2.0"]);
    assert_eq!(names_in(&root.path().join("linux-x86_64")), ["0.2.0"]);
}

/// U11 final pass H4 (ROL-017, U11 review F5): the check of the folder holds the lock of the
/// folder, as the open, the keep and the prune do.
#[tokio::test]
async fn rol_017_the_check_of_the_folder_waits_for_the_lock_of_the_folder() {
    let (key, public) = key();
    let host = Host::start(vec![signed(&key, "0.3.0", DAEMON)]).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    fetched(&host, "0.3.0", &public, &shelf).await.unwrap();
    let holder = std::fs::File::open(root.path().join(".lock")).unwrap();
    holder.lock().unwrap();
    let checking = std::thread::spawn(move || shelf.held(&public).map(|held| held.len()));
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(
        !checking.is_finished(),
        "the check waits for the other holder"
    );
    drop(holder);
    assert_eq!(checking.join().unwrap().unwrap(), 1);
}

#[tokio::test]
async fn a_second_fetch_of_a_kept_release_replaces_its_folder_with_the_checked_bytes() {
    let (key, public) = key();
    let host = Host::start(vec![signed(&key, "0.3.0", DAEMON)]).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    let kept = fetched(&host, "0.3.0", &public, &shelf).await.unwrap();
    std::fs::write(&kept.file, b"changed").unwrap();
    let again = fetched(&host, "0.3.0", &public, &shelf).await.unwrap();
    assert_eq!(std::fs::read(&again.file).unwrap(), DAEMON);
    assert_eq!(names_in(root.path()), ["linux-x86_64"]);
    assert_eq!(shelf.held(&public).unwrap(), [again]);
}

#[tokio::test]
async fn a_folder_of_a_different_key_is_not_held() {
    let (key, public) = key();
    let (_, other) = super::host::key();
    let host = Host::start(vec![signed(&key, "0.3.0", DAEMON)]).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    fetched(&host, "0.3.0", &public, &shelf).await.unwrap();
    assert_eq!(shelf.held(&other).unwrap(), []);
}

#[test]
fn the_folder_is_private_and_a_stopped_fetch_leaves_nothing_after_the_next_open() {
    let root = tempfile::tempdir().unwrap();
    let shelf = root.path().join("releases");
    Shelf::open(&shelf).unwrap();
    std::fs::create_dir(shelf.join(".incoming-stopped")).unwrap();
    std::fs::write(shelf.join(".incoming-stopped/anima-daemon"), DAEMON).unwrap();
    Shelf::open(&shelf).unwrap();
    assert_eq!(names_in(&shelf), NO_NAME);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = std::fs::metadata(&shelf).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }
}
