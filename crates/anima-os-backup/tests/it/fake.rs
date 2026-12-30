//! A program that writes what the restic documentation says that restic writes. The shapes are
//! from "JSON output" and "Exit codes" of
//! <https://restic.readthedocs.io/en/stable/075_scripting.html> (read on 2026-12-29; statuses 10
//! and 11 since restic 0.17.0, status 12 since 0.17.1), and were compared with restic 0.20.0.
use std::{
    fs,
    os::unix::fs::{PermissionsExt as _, symlink},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

use anima_os_backup::{CopyId, Drive, Engine, Location, Manifest, Part, Place, Repository, Thing};
use tempfile::TempDir;

pub const COPY: &str = "5a7fc3a1d2e4b6980716253443526170fedcba98765432100123456789abcdef";
static GO: AtomicBool = AtomicBool::new(false);

pub struct Fake {
    pub folder: TempDir,
    pub engine: Engine,
    pub place: Place,
}

impl Fake {
    /// `behaviour` is shell text; `$here` is the folder of this test.
    pub fn new(behaviour: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("restic");
        let source = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/it/fake-restic.sh");
        symlink(source, &program).unwrap();
        fs::write(folder.path().join("behaviour"), behaviour).unwrap();
        fs::create_dir(folder.path().join("place")).unwrap();
        fs::create_dir(folder.path().join("source")).unwrap();
        Self {
            engine: Engine::new(program, folder.path().join("cache")),
            place: folder_place(folder.path()),
            folder,
        }
    }

    pub fn repository(&self) -> Repository<'_> {
        self.engine.at(&self.place, &GO)
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    /// The arguments of all calls, one on each line; empty when restic never started.
    pub fn arguments(&self) -> String {
        fs::read_to_string(self.path("arguments")).unwrap_or_default()
    }
}

pub fn folder_place(folder: &Path) -> Place {
    let password_file = folder.join("password");
    fs::write(&password_file, "correct horse").unwrap();
    fs::set_permissions(&password_file, fs::Permissions::from_mode(0o600)).unwrap();
    Place {
        location: Location::Folder {
            folder: folder.join("place"),
            drive: Drive::AnyOnPurpose,
        },
        password_file,
        read_only: false,
    }
}

pub fn copy_id() -> CopyId {
    COPY.parse().unwrap()
}

pub fn manifest(thing: &str) -> Manifest {
    let thing: Thing = thing.parse().unwrap();
    let part = Part {
        name: "files".into(),
        bytes: 1,
    };
    Manifest::new(thing, vec![part], vec![])
}
