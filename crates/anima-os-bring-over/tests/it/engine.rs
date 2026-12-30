//! One pass of the copy, from one folder to another.
use std::{
    cell::Cell,
    ffi::CStr,
    fs::{self, File},
    os::{
        fd::OwnedFd,
        unix::fs::{MetadataExt as _, PermissionsExt, symlink},
    },
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use anima_os_bring_over::{
    Error, Result,
    engine::{
        Access, Amount, Finished,
        again::{Again, Opened, Reading, Trouble},
        copying::Copying,
        skips::{Missing, Skips},
        staging::Staging,
        survey::{Survey, Tally},
        walk::{Left, walk},
    },
    path::SourcePath,
};
use tempfile::TempDir;
use uuid::Uuid;

use crate::world::own_access;

const JOB: Uuid = Uuid::from_u128(7);

pub struct Pass {
    root: TempDir,
    pub skip: Vec<SourcePath>,
    pub access: Access,
}

pub fn open(path: &Path) -> OwnedFd {
    File::open(path).unwrap().into()
}

pub fn path(text: &str) -> SourcePath {
    text.to_owned().try_into().unwrap()
}

impl Pass {
    pub fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("source/top")).unwrap();
        fs::create_dir(root.path().join("shared")).unwrap();
        Self {
            root,
            skip: Vec::new(),
            access: own_access(),
        }
    }

    pub fn source(&self, name: &str) -> PathBuf {
        self.root.path().join("source/top").join(name)
    }

    pub fn staged(&self, name: &str) -> PathBuf {
        let staging = format!("shared/.anima-bring-{JOB}");
        self.root.path().join(staging).join(name)
    }

    pub fn staging(&self) -> Staging {
        Staging::open(open(&self.root.path().join("shared")), JOB, None).unwrap()
    }

    pub fn copy(&self, pulse: &mut dyn FnMut(Amount) -> Result<()>) -> Result<Tally> {
        let staging = self.staging();
        let mut finished = Finished::open(&self.root.path().join("finished"))?;
        finished.true_times = true;
        let mut beat = |done| pulse(done);
        let mut copying = Copying::new(&staging, self.access, &mut finished, &mut beat);
        let top = path("top");
        let parts: Vec<_> = self.skip.iter().collect();
        let mut skips = Skips::new(&top, &parts, &[], Missing::Known(&[]));
        let mut connect = |_: &str| Ok(Opened::Refused);
        let mut trouble = Trouble::default();
        let mut again = Again::new(&mut connect, &mut trouble, Reading::SYSTEM);
        copying.bring(0, (open(&self.source("")), &top), (&mut skips, &mut again))?;
        assert_eq!(copying.sweep(0, &top)?, copying.tally.found.files);
        Ok(copying.tally)
    }

    fn check(&self) -> (Amount, Vec<(String, String)>) {
        let mut beat = |_: Amount| Ok(());
        let mut survey = Survey::new(Tally::default(), &mut beat);
        let top = path("top");
        let parts: Vec<_> = self.skip.iter().collect();
        let mut skips = Skips::new(&top, &parts, &[], Missing::Tell);
        let mut connect = |_: &str| Ok(Opened::Refused);
        let mut trouble = Trouble::default();
        let mut again = Again::new(&mut connect, &mut trouble, Reading::SYSTEM);
        walk(
            open(&self.source("")),
            &top,
            (&mut skips, &mut again),
            &mut survey,
        )
        .unwrap();
        let left = survey.tally.left.into_iter();
        let mut left: Vec<_> = left
            .map(|left| (left.path, serde_json::to_value(left.code).unwrap()))
            .map(|(path, code)| (path, code.as_str().unwrap().to_owned()))
            .collect();
        left.sort();
        (survey.tally.found, left)
    }
}

const QUIET: fn(Amount) -> Result<()> = |_| Ok(());

#[test]
fn a_folder_comes_whole_with_its_times_and_the_rights_of_the_shared_folder() {
    let pass = Pass::new();
    fs::create_dir_all(pass.source("a/deep/empty")).unwrap();
    fs::write(pass.source("a/deep/film"), vec![7; 3 << 20]).unwrap();
    fs::write(pass.source("tool: \"x\" é"), "run").unwrap();
    fs::set_permissions(
        pass.source("tool: \"x\" é"),
        PermissionsExt::from_mode(0o755),
    )
    .unwrap();
    let old = SystemTime::UNIX_EPOCH + Duration::new(1_000_000_000, 5000);
    for name in ["a/deep/film", "a/deep"] {
        File::open(pass.source(name))
            .unwrap()
            .set_modified(old)
            .unwrap();
    }

    let done = pass.copy(&mut { QUIET }).unwrap();

    assert_eq!((done.found.files, done.found.bytes), (2, 3 + (3 << 20)));
    assert_eq!(
        fs::read(pass.staged("0/a/deep/film")).unwrap(),
        vec![7; 3 << 20]
    );
    assert_eq!(fs::read(pass.staged("0/tool: \"x\" é")).unwrap(), b"run");
    let mode = |name: &str| fs::metadata(pass.staged(name)).unwrap().mode() & 0o7777;
    assert_eq!(
        mode("0/tool: \"x\" é"),
        0o660,
        "no right to run and no set-id bit comes"
    );
    assert_eq!((mode("0/a/deep/empty"), mode("")), (0o770, 0o700));
    for name in ["0/a/deep/film", "0/a/deep"] {
        let copied = fs::metadata(pass.staged(name)).unwrap().modified().unwrap();
        assert_eq!(copied, old, "{name}");
    }
}

#[test]
#[ignore = "needs root, and a system that lets it set the set-group-ID bit"]
fn root_gives_the_files_to_the_account_of_the_shared_folders() {
    let mut pass = Pass::new();
    pass.access = Access {
        group: 60601,
        ..Access::SHARED
    };
    fs::create_dir(pass.source("a")).unwrap();
    fs::write(pass.source("a/b"), "x").unwrap();
    fs::set_permissions(pass.source("a/b"), PermissionsExt::from_mode(0o6755)).unwrap();
    pass.copy(&mut { QUIET }).unwrap();
    assert_eq!((Access::SHARED.owner, Access::SHARED.group), (60600, 60600));
    let rights = |name: &str| {
        let found = fs::metadata(pass.staged(name)).unwrap();
        (found.uid(), found.gid(), found.mode() & 0o7777)
    };
    assert_eq!(rights("0/a"), (60600, 60601, 0o2770));
    assert_eq!(rights("0/a/b"), (60600, 60601, 0o660));
}

#[test]
fn links_and_special_files_stay_and_the_check_names_them() {
    let mut pass = Pass::new();
    fs::write(pass.source("kept"), "1234").unwrap();
    fs::create_dir(pass.source("raw")).unwrap();
    fs::write(pass.source("raw/big"), "left out").unwrap();
    fs::write(pass.source("bad\nname"), "x").unwrap();
    symlink("/etc", pass.source("out")).unwrap();
    symlink("kept", pass.source("inside")).unwrap();
    let pipe: &CStr = &std::ffi::CString::new(pass.source("pipe").to_str().unwrap()).unwrap();
    rustix::fs::mknodat(
        rustix::fs::CWD,
        pipe,
        rustix::fs::FileType::Fifo,
        rustix::fs::Mode::RUSR,
        0,
    )
    .unwrap();
    pass.skip = vec![path("top/raw")];

    let (found, left) = pass.check();
    assert_eq!((found.files, found.bytes), (1, 4));
    let left: Vec<_> = left.iter().map(|(path, code)| (&**path, &**code)).collect();
    let expected = [
        ("top/bad\nname", "bad_path"),
        ("top/inside", "link"),
        ("top/out", "link"),
        ("top/pipe", "special"),
    ];
    assert_eq!(left, expected);
    assert!(!pass.staged("").exists(), "the check writes nothing");

    assert_eq!(pass.copy(&mut { QUIET }).unwrap().found.files, 1);
    assert_eq!(fs::read_dir(pass.staged("0")).unwrap().count(), 1);
}

#[test]
fn a_file_that_changes_during_the_copy_is_copied_again() {
    let pass = Pass::new();
    fs::write(pass.source("log"), vec![1; 2 << 20]).unwrap();
    let changes = Cell::new(1);
    let change = |_: Amount| {
        if changes.get() > 0 {
            changes.set(changes.get() - 1);
            let mut bytes = vec![1; 2 << 20];
            bytes[0] = 2 + changes.get();
            // The time alone can stay the same within one tick of the clock.
            std::thread::sleep(Duration::from_millis(20));
            fs::write(pass.source("log"), bytes).unwrap();
        }
        Ok(())
    };
    pass.copy(&mut { change }).unwrap();
    assert_eq!(fs::read(pass.staged("0/log")).unwrap()[0], 2);

    fs::write(pass.source("log"), vec![3; 2 << 20]).unwrap();
    changes.set(200);
    let left = pass.copy(&mut { change }).unwrap().left;
    assert_eq!((left.len(), left[0].code), (1, Left::Changing));
    assert!(
        !pass.staged("0/log").exists(),
        "nobody agreed to the old one"
    );
}

#[test]
fn a_byte_that_the_drive_gives_back_wrong_is_never_accepted() {
    let pass = Pass::new();
    fs::write(pass.source("photo"), vec![1; 2 << 20]).unwrap();
    let (part, faults) = (pass.staged("part"), Cell::new(1));
    let damage = |_: Amount| {
        if faults.get() > 0 {
            faults.set(faults.get() - 1);
            let file = File::options().write(true).open(&part).unwrap();
            std::os::unix::fs::FileExt::write_at(&file, &[9], 0).unwrap();
        }
        Ok(())
    };
    pass.copy(&mut { damage }).unwrap();
    assert_eq!(fs::read(pass.staged("0/photo")).unwrap(), vec![1; 2 << 20]);

    fs::write(pass.source("second"), vec![1; 2 << 20]).unwrap();
    // The last change of each try comes while the copy is read back, so it is not seen there.
    let damage = |_: Amount| {
        if let Ok(file) = File::options().write(true).open(&part) {
            std::os::unix::fs::FileExt::write_at(&file, &[9], 0).unwrap();
        }
        Ok(())
    };
    assert_eq!(pass.copy(&mut { damage }).err(), Some(Error::BadChecksum));
    assert!(!pass.staged("0/second").exists());
}

#[test]
fn a_second_pass_copies_only_what_is_not_safe() {
    let pass = Pass::new();
    for name in ["a", "b", "c", "d"] {
        fs::write(pass.source(name), name).unwrap();
    }
    // It stops with a half file.
    fs::write(pass.source("z-big"), vec![1; 4 << 20]).unwrap();
    let stop = |done: Amount| {
        if done.bytes > (2 << 20) {
            Err(Error::SourceGone)
        } else {
            Ok(())
        }
    };
    assert_eq!(pass.copy(&mut { stop }).err(), Some(Error::SourceGone));
    assert!(!pass.staged("0/z-big").exists(), "a half file has no name");

    pass.copy(&mut { QUIET }).unwrap();
    let inode = |name: &str| fs::metadata(pass.staged(name)).unwrap().ino();
    let before = (inode("0/a"), inode("0/b"));
    fs::write(pass.source("b"), "changed").unwrap();
    fs::remove_file(pass.staged("0/c")).unwrap();
    fs::write(pass.staged("0/d"), "torn").unwrap();
    let done = pass.copy(&mut { QUIET }).unwrap();
    assert_eq!(done.found.files, 5);
    assert_eq!(inode("0/a"), before.0, "it was safe");
    assert_ne!(inode("0/b"), before.1);
    for (name, text) in [("0/a", "a"), ("0/b", "changed"), ("0/c", "c"), ("0/d", "d")] {
        assert_eq!(fs::read_to_string(pass.staged(name)).unwrap(), text);
    }
}

#[test]
fn a_copy_that_is_not_in_the_list_is_not_trusted() {
    let pass = Pass::new();
    fs::write(pass.source("a"), "right").unwrap();
    pass.copy(&mut { QUIET }).unwrap();
    // A power loss took the last line of the list, and the bytes of the file.
    fs::write(pass.root.path().join("finished"), "").unwrap();
    let time = fs::metadata(pass.source("a")).unwrap().modified().unwrap();
    fs::write(pass.staged("0/a"), "wrong").unwrap();
    let staged = File::options().write(true).open(pass.staged("0/a"));
    staged.unwrap().set_modified(time).unwrap();
    pass.copy(&mut { QUIET }).unwrap();
    assert_eq!(fs::read_to_string(pass.staged("0/a")).unwrap(), "right");
}

#[test]
fn a_very_deep_folder_ends_with_a_word_and_not_with_a_crash() {
    let pass = Pass::new();
    fs::create_dir_all(pass.source(&["d"; 200].join("/"))).unwrap();
    fs::write(pass.source("d/file"), "x").unwrap();
    let (found, left) = pass.check();
    assert_eq!((found.files, left.len(), &*left[0].1), (1, 1, "bad_path"));
    pass.copy(&mut { QUIET }).unwrap();
    pass.staging().remove().unwrap();
    assert!(!pass.staged("").exists());
}
