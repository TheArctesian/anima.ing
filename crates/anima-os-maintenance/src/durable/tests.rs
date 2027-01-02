use super::{read_only, replace, replace_with};
use std::{
    fs,
    io::{self, Write as _},
    os::unix::fs::{FileTypeExt as _, PermissionsExt as _, symlink},
    path::Path,
};

fn mode(path: &Path) -> u32 {
    fs::symlink_metadata(path).unwrap().permissions().mode() & 0o7777
}

#[test]
fn a_filesystem_that_takes_no_writes_is_not_a_mount_that_is_read_only() {
    let mounts = "\
30 1 0:25 /@root / rw,noatime shared:1 - btrfs /dev/vda2 rw,compress=zstd:3,subvol=/@root
31 30 0:25 /@persist /persist ro,noatime shared:2 - btrfs /dev/vda2 rw,subvol=/@persist
32 30 0:40 / /early rw - btrfs /dev/vdb1 ro,degraded
33 30 0:41 / /early rw - tmpfs tmpfs rw
34 30 0:42 / /lost rw,noatime shared:3 master:1 - btrfs /dev/vdc2 ro,degraded,subvol=/";
    assert!(!read_only(mounts, "/persist"));
    assert!(!read_only(mounts, "/early"));
    assert!(read_only(mounts, "/lost"));
    assert!(!read_only(mounts, "/absent"));
}

#[test]
fn replaces_the_target_and_leaves_no_temporary_file() {
    let folder = tempfile::tempdir().unwrap();
    let target = folder.path().join("state.json");
    fs::write(&target, b"old").unwrap();

    replace(&target, b"new", 0o600).unwrap();

    assert_eq!(fs::read(&target).unwrap(), b"new");
    assert!(!folder.path().join("state.pending").exists());
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn creates_a_target_that_did_not_exist() {
    let folder = tempfile::tempdir().unwrap();
    let target = folder.path().join("marker");

    replace(&target, b"", 0o600).unwrap();

    assert_eq!(fs::read(&target).unwrap(), b"");
}

#[test]
fn the_new_file_has_the_mode_of_the_caller_not_of_the_old_file() {
    let folder = tempfile::tempdir().unwrap();
    let target = folder.path().join("state.json");
    fs::write(&target, b"old").unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o644)).unwrap();

    replace(&target, b"private", 0o600).unwrap();
    assert_eq!(mode(&target), 0o600);

    replace(&target, b"group", 0o640).unwrap();
    assert_eq!(mode(&target), 0o640);
}

#[test]
fn a_failed_write_leaves_the_old_contents_and_no_temporary_file() {
    let folder = tempfile::tempdir().unwrap();
    let target = folder.path().join("state.json");
    fs::write(&target, b"old contents").unwrap();

    let error = replace_with(&target, 0o600, |file| {
        file.write_all(b"half of the new")?;
        Err(io::Error::other("the disk is full"))
    })
    .unwrap_err();

    assert_eq!(error.to_string(), "the disk is full");
    assert_eq!(fs::read(&target).unwrap(), b"old contents");
    assert!(!folder.path().join("state.pending").exists());
}

#[test]
fn refuses_a_fifo_in_place_of_the_temporary_file_without_opening_it() {
    let folder = tempfile::tempdir().unwrap();
    let target = folder.path().join("state.json");
    let temporary = folder.path().join("state.pending");
    fs::write(&target, b"old").unwrap();
    nix::unistd::mkfifo(&temporary, nix::sys::stat::Mode::S_IRWXU).unwrap();

    let error = replace(&target, b"new", 0o600).unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(&target).unwrap(), b"old");
    assert!(
        fs::symlink_metadata(&temporary)
            .unwrap()
            .file_type()
            .is_fifo()
    );
}

#[test]
fn refuses_a_symbolic_link_in_place_of_the_temporary_file() {
    let folder = tempfile::tempdir().unwrap();
    let target = folder.path().join("state.json");
    let elsewhere = folder.path().join("elsewhere");
    fs::write(&target, b"old").unwrap();
    fs::write(&elsewhere, b"not yours").unwrap();
    symlink(&elsewhere, folder.path().join("state.pending")).unwrap();

    let error = replace(&target, b"new", 0o600).unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(&target).unwrap(), b"old");
    assert_eq!(fs::read(&elsewhere).unwrap(), b"not yours");
}

#[test]
fn removes_the_temporary_file_that_an_interrupted_replace_left() {
    let folder = tempfile::tempdir().unwrap();
    let target = folder.path().join("state.json");
    fs::write(folder.path().join("state.pending"), b"torn").unwrap();

    replace(&target, b"whole", 0o600).unwrap();

    assert_eq!(fs::read(&target).unwrap(), b"whole");
    assert!(!folder.path().join("state.pending").exists());
}

#[test]
fn refuses_a_target_that_has_the_temporary_extension() {
    let folder = tempfile::tempdir().unwrap();
    let target = folder.path().join("state.pending");

    let error = replace(&target, b"new", 0o600).unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    assert!(!target.exists());
}

#[test]
fn a_missing_folder_is_an_error() {
    let folder = tempfile::tempdir().unwrap();

    let error = replace(&folder.path().join("absent/state.json"), b"new", 0o600).unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::NotFound);
}
