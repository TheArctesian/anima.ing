use std::os::unix::fs::{PermissionsExt as _, symlink};
use uuid::Uuid;

use super::*;

fn key() -> SavedWorkspace {
    SavedWorkspace {
        account: Uuid::now_v7(),
        repository: Uuid::now_v7(),
    }
}

fn folder(base: &Path, name: &str) -> PathBuf {
    let path = base.join(name);
    fs::create_dir(&path).expect("create directory");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).expect("set mode");
    path.canonicalize().expect("full path")
}

fn user() -> Identity {
    Identity(rustix::process::getuid().as_raw())
}

#[test]
fn th231_same_account_and_repository_are_exclusive_until_release() {
    let base = tempfile::tempdir().expect("root");
    let id = key();
    let lease = Lease::acquire(base.path(), id).expect("exclusive");
    assert!(Lease::acquire(base.path(), id).is_err());
    for other in [
        SavedWorkspace {
            account: Uuid::now_v7(),
            ..id
        },
        SavedWorkspace {
            repository: Uuid::now_v7(),
            ..id
        },
    ] {
        let independent = Lease::acquire(base.path(), other).expect("other checkout");
        assert_ne!(independent.archive, lease.archive);
    }
    drop(lease);
    assert!(Lease::acquire(base.path(), id).is_ok());
}

#[test]
fn th231_only_a_private_directory_without_links_is_accepted() {
    let base = tempfile::tempdir().expect("root");
    let path = folder(base.path(), "store");
    assert!(private_folder(&path, user().0).is_ok());
    assert!(private_folder(&path, user().0.wrapping_add(1)).is_err());
    let link = path.with_file_name("link");
    symlink(&path, &link).expect("link");
    assert!(private_folder(&link, user().0).is_err());
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("set mode");
    assert!(private_folder(&path, user().0).is_err());
}

#[tokio::test]
async fn th231_restore_in_a_new_slot_keeps_uncommitted_work_without_the_home() {
    let base = tempfile::tempdir().expect("root");
    let store = folder(base.path(), "store");
    let old = folder(base.path(), "old");
    let new = folder(base.path(), "new");
    let home = folder(base.path(), "home");
    let id = key();
    let children = Children {
        program: PathBuf::new(),
        switch: false,
    };
    let command = |path: &Path| tar(&children, user(), path).expect("tar");
    let lease = Lease::acquire(&store, id).expect("first session");
    assert!(!lease.restore(command(&old)).await.expect("empty"));
    fs::write(home.join("credential"), "private").expect("login");
    fs::write(folder(&old, ".git").join("HEAD"), "branch").expect("head");
    fs::write(old.join("draft"), "work").expect("untracked");
    symlink(&home, old.join("link")).expect("symlink");
    lease.save(&children, user(), &old).await.expect("save");
    let link = old.with_file_name("redirected");
    symlink(&home, &link).expect("replaced checkout");
    assert!(lease.save(&children, user(), &link).await.is_err());
    drop(lease);
    let lease = Lease::acquire(&store, id).expect("second session");
    assert!(lease.restore(command(&new)).await.expect("restore"));
    assert_eq!(fs::read(new.join("draft")).expect("draft"), b"work");
    assert_eq!(fs::read(new.join(".git/HEAD")).expect("head"), b"branch");
    assert!(new.join("link").is_symlink());
    assert!(!new.join("credential").exists());
    fs::write(&lease.archive, "damaged").expect("corrupt");
    assert!(lease.restore(command(&new)).await.is_err());
}

#[tokio::test]
async fn th231_exceeding_either_bound_keeps_the_previous_archive_and_removes_staging() {
    let base = tempfile::tempdir().expect("root");
    let store = folder(base.path(), "store");
    let workspace = folder(base.path(), "work");
    let lease = Lease::acquire(&store, key()).expect("lock");
    fs::write(&lease.archive, "previous").expect("existing archive");
    let mut command = Command::new(TAR);
    command.current_dir(&workspace);
    let error = lease
        .save_bounded(command, 512, TRANSFER_TIME)
        .await
        .expect_err("too large");
    assert_eq!(error.kind(), io::ErrorKind::FileTooLarge);
    let mut slow = Command::new("/bin/sh");
    slow.args(["-c", "exec /bin/sleep 30"]).kill_on_drop(true);
    let error = lease
        .save_bounded(slow, MAX_BYTES, Duration::from_millis(100))
        .await
        .expect_err("timeout");
    assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    assert_eq!(fs::read(&lease.archive).expect("kept"), b"previous");
    assert_eq!(
        fs::read_dir(&store).expect("store").count(),
        2,
        "archive and lock only"
    );
}

#[tokio::test]
async fn th231_oversized_restore_fails_before_starting_tar() {
    let base = tempfile::tempdir().expect("root");
    let lease = Lease::acquire(base.path(), key()).expect("lock");
    File::create(&lease.archive)
        .expect("archive")
        .set_len(MAX_BYTES + 1)
        .expect("sparse file");
    let error = lease
        .restore(Command::new("must-not-start"))
        .await
        .expect_err("too large");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}
