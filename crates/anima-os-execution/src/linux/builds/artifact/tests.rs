use super::*;
use std::{
    os::unix::fs::{DirBuilderExt, symlink},
    path::PathBuf,
    process::Command,
};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("anima-artifact-{}", uuid::Uuid::now_v7()));
        fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn artifact_handoff_refuses_symbolic_and_hard_links() {
    let temporary = Scratch::new();
    let work = temporary.0.join("work");
    fs::create_dir(&work).unwrap();
    let target = temporary.0.join("elsewhere");
    fs::write(&target, b"private").unwrap();
    let archive = work.join("image.oci");

    symlink(&target, &archive).unwrap();
    assert!(handoff(&work).is_err());
    fs::remove_file(&archive).unwrap();
    fs::hard_link(&target, &archive).unwrap();
    assert!(handoff(&work).is_err());
    assert_eq!(fs::read(target).unwrap(), b"private");
}

#[test]
#[ignore = "requires root in a disposable Linux environment with setpriv"]
fn the_stopped_builder_hands_the_private_archive_to_capability_free_root() {
    assert!(Uid::effective().is_root());
    let temporary = Scratch::new();
    let work = temporary.0.join("work");
    fs::create_dir(&work).unwrap();
    let archive = work.join("image.oci");
    let cache = work.join("cache");
    fs::write(&archive, b"verified OCI bytes").unwrap();
    fs::write(&cache, b"private cache").unwrap();
    for path in [&work, &archive, &cache] {
        let file = fs::File::open(path).unwrap();
        fchown(
            &file,
            Some(Uid::from_raw(12345)),
            Some(Gid::from_raw(12345)),
        )
        .unwrap();
        let mode = if path == &work { 0o700 } else { 0o600 };
        file.set_permissions(fs::Permissions::from_mode(mode))
            .unwrap();
    }
    let read = |path: &Path| {
        Command::new("setpriv")
            .args(["--bounding-set=-all", "--", "cat"])
            .arg(path)
            .output()
            .unwrap()
    };
    assert!(!read(&archive).status.success());
    handoff(&work).unwrap();
    handoff(&work).unwrap();
    let observed = read(&archive);
    assert!(observed.status.success(), "{observed:?}");
    assert_eq!(observed.stdout, b"verified OCI bytes");
    assert!(!read(&cache).status.success());
    assert_eq!(archive.metadata().unwrap().mode() & 0o7777, 0o400);
    assert_eq!(work.metadata().unwrap().mode() & 0o7777, 0o700);
}
