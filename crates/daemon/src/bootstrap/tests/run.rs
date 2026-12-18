//! Whole runs of the bootstrap on a temporary root, with the fake systemd (U28; ROL-010, ROL-011,
//! ROL-018, ROL-029, ROL-030, ROL-044).

use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use release_record::{Refusal as RecordRefusal, Target};

use super::machine::{Fake, NewDaemon};
use super::{NEW_PROGRAM, VERSION, key, legacy_machine, me, release, version};
use crate::bootstrap::check::Failure;
use crate::bootstrap::journal::{self, Action, Phase};
use crate::bootstrap::layout::{DAEMON_UNIT, Paths, UPDATE_PATH, UPDATE_UNIT};
use crate::bootstrap::legacy::Refusal;
use crate::bootstrap::release::{ReleaseError, ReleaseFolder};
use crate::bootstrap::run::{Bootstrap, BootstrapError, Outcome};

struct Bench {
    _root: tempfile::TempDir,
    paths: Paths,
    run: Bootstrap,
    fake: Fake,
}

fn bench(new_daemon: NewDaemon) -> Bench {
    let root = tempfile::tempdir().unwrap();
    let paths = legacy_machine(root.path());
    let folder = root.path().join("release");
    let public = release(&folder, &key(), NEW_PROGRAM);
    let run = Bootstrap {
        paths: paths.clone(),
        key: public,
        target: Target::LinuxX8664,
        release: ReleaseFolder {
            folder,
            version: version(VERSION),
        },
        account: me(),
        user_units: Vec::new(),
    };
    let fake = Fake::new(&paths, new_daemon);
    Bench {
        _root: root,
        paths,
        run,
        fake,
    }
}

/// Each entry below `folder` but the mark of the check: its path, bytes, mode, owner and inode.
fn snapshot(folder: &Path) -> Vec<(PathBuf, Vec<u8>, u32, u32, u64)> {
    let mut found = Vec::new();
    let mut open = vec![folder.to_owned()];
    while let Some(next) = open.pop() {
        let meta = std::fs::symlink_metadata(&next).unwrap();
        let bytes = if meta.is_dir() {
            for entry in std::fs::read_dir(&next).unwrap() {
                let path = entry.unwrap().path();
                if !path.ends_with("check") {
                    open.push(path);
                }
            }
            Vec::new()
        } else {
            std::fs::read(&next).unwrap()
        };
        found.push((next, bytes, meta.mode(), meta.uid(), meta.ino()));
    }
    found.sort();
    found
}

#[test]
fn u28_rol_044_a_legacy_daemon_gets_the_layout_of_the_second_unit_and_keeps_its_folder() {
    let mut bench = bench(NewDaemon::Good);
    let before = snapshot(&bench.paths.home);
    let outcome = bench.run.run(&mut bench.fake, false).unwrap();
    assert_eq!(
        outcome,
        Outcome::Kept {
            dropped: Vec::new()
        }
    );
    let paths = &bench.paths;
    // ROL-018: the same files, bytes, modes, owners and inodes; nothing was moved or rewritten.
    assert_eq!(snapshot(&paths.home), before);
    assert_eq!(std::fs::read(paths.current()).unwrap(), NEW_PROGRAM);
    let (current, updater) = (
        paths.current().metadata().unwrap(),
        paths.updater().metadata().unwrap(),
    );
    assert_eq!(
        (current.ino(), current.mode() & 0o777),
        (updater.ino(), 0o755)
    );
    for name in [UPDATE_UNIT, UPDATE_PATH] {
        assert_eq!(paths.unit(name).metadata().unwrap().mode() & 0o777, 0o644);
    }
    let unit = std::fs::read_to_string(paths.unit(DAEMON_UNIT)).unwrap();
    assert!(unit.contains(&format!("\nExecStart={} run\n", paths.current().display())));
    assert_eq!(bench.fake.running.as_deref(), paths.current().to_str());
    assert!(
        bench
            .fake
            .calls
            .iter()
            .any(|call| call == "start anima-daemon-update.path")
    );
    let kept = journal::parse(&std::fs::read(paths.journal()).unwrap()).unwrap();
    assert_eq!((kept.phase, kept.version.as_str()), (Phase::Kept, VERSION));
}

#[test]
fn u28_a_second_run_after_a_kept_bootstrap_changes_nothing() {
    let mut bench = bench(NewDaemon::Good);
    bench.run.run(&mut bench.fake, false).unwrap();
    let (home, calls) = (snapshot(&bench.paths.home), bench.fake.calls.len());
    let unit = std::fs::read(bench.paths.unit(DAEMON_UNIT)).unwrap();
    assert_eq!(
        bench.run.run(&mut bench.fake, false).unwrap(),
        Outcome::AlreadyDone
    );
    assert_eq!(snapshot(&bench.paths.home), home);
    assert_eq!(std::fs::read(bench.paths.unit(DAEMON_UNIT)).unwrap(), unit);
    assert_eq!(
        bench.fake.calls.len(),
        calls,
        "a second run asks systemd for no change"
    );
}

fn assert_legacy_back(bench: &Bench, legacy: &[u8], home: &[(PathBuf, Vec<u8>, u32, u32, u64)]) {
    let paths = &bench.paths;
    assert_eq!(std::fs::read(paths.unit(DAEMON_UNIT)).unwrap(), legacy);
    assert!(
        !paths.programs.exists(),
        "the program folder that the bootstrap made is gone"
    );
    assert!(!paths.unit(UPDATE_UNIT).exists() && !paths.unit(UPDATE_PATH).exists());
    assert_eq!(
        bench.fake.running.as_deref(),
        Some("/usr/local/bin/anima-daemon")
    );
    assert_eq!(snapshot(&paths.home), home);
    let journal = journal::parse(&std::fs::read(paths.journal()).unwrap()).unwrap();
    assert_eq!(journal.phase, Phase::RolledBack);
}

#[test]
fn u28_rol_030_a_new_daemon_that_crashes_is_rolled_back_after_three_failed_starts() {
    let mut bench = bench(NewDaemon::Crashes);
    let legacy = std::fs::read(bench.paths.unit(DAEMON_UNIT)).unwrap();
    let home = snapshot(&bench.paths.home);
    let outcome = bench.run.run(&mut bench.fake, false).unwrap();
    assert_eq!(outcome, Outcome::RolledBack(Failure::StartFailed));
    assert!(
        bench.fake.now_ms < 30_000,
        "three failed starts end the check early"
    );
    assert_legacy_back(&bench, &legacy, &home);
}

#[test]
fn u28_rol_029_a_new_daemon_with_no_check_in_three_minutes_is_rolled_back() {
    let mut bench = bench(NewDaemon::Silent);
    let legacy = std::fs::read(bench.paths.unit(DAEMON_UNIT)).unwrap();
    let home = snapshot(&bench.paths.home);
    let outcome = bench.run.run(&mut bench.fake, false).unwrap();
    assert_eq!(outcome, Outcome::RolledBack(Failure::NoCheck));
    assert!(bench.fake.now_ms >= 181_000);
    assert_legacy_back(&bench, &legacy, &home);
    // The operator may ask again; the run starts from the legacy installation.
    bench.fake.new_daemon = NewDaemon::Good;
    assert_eq!(
        bench.run.run(&mut bench.fake, false).unwrap(),
        Outcome::Kept {
            dropped: Vec::new()
        }
    );
}

#[test]
fn u28_a_failed_start_of_the_new_daemon_puts_the_legacy_one_back() {
    let mut bench = bench(NewDaemon::Good);
    let legacy = std::fs::read(bench.paths.unit(DAEMON_UNIT)).unwrap();
    let home = snapshot(&bench.paths.home);
    bench.fake.fails = Some("enable");
    let error = bench.run.run(&mut bench.fake, false).unwrap_err();
    assert!(
        matches!(
            error,
            BootstrapError::Io {
                step: "enable the units",
                ..
            }
        ),
        "{error}"
    );
    assert_legacy_back(&bench, &legacy, &home);
}

#[test]
fn u28_rol_011_a_changed_program_or_a_foreign_key_installs_nothing() {
    for change in ["program", "key"] {
        let mut bench = bench(NewDaemon::Good);
        if change == "program" {
            std::fs::write(
                bench.run.release.folder.join("anima-daemon"),
                b"other bytes",
            )
            .unwrap();
        } else {
            release(&bench.run.release.folder, &key(), NEW_PROGRAM);
        }
        let legacy = std::fs::read(bench.paths.unit(DAEMON_UNIT)).unwrap();
        let error = bench.run.run(&mut bench.fake, false).unwrap_err();
        let expected = if change == "program" {
            RecordRefusal::FileMismatch
        } else {
            RecordRefusal::RecordSignature
        };
        // The record is checked before any write, the file as it is copied: neither restarts the
        // legacy daemon nor leaves a file.
        assert!(
            matches!(&error, BootstrapError::Release(ReleaseError::Refused(r)) if *r == expected),
            "{error}"
        );
        assert!(!bench.paths.programs.exists() && !bench.paths.journal().exists());
        assert!(bench.fake.calls.is_empty(), "{:?}", bench.fake.calls);
        assert_eq!(
            std::fs::read(bench.paths.unit(DAEMON_UNIT)).unwrap(),
            legacy
        );
        assert_eq!(
            bench.fake.running.as_deref(),
            Some("/usr/local/bin/anima-daemon")
        );
    }
}

#[test]
fn u28_a_run_that_a_stop_cut_short_is_rolled_back_then_done_again() {
    let mut bench = bench(NewDaemon::Good);
    bench.run.run(&mut bench.fake, false).unwrap();
    // As if the run had stopped in its check: the journal says Checking.
    let mut cut = journal::parse(&std::fs::read(bench.paths.journal()).unwrap()).unwrap();
    cut.phase = Phase::Checking;
    std::fs::write(bench.paths.journal(), journal::render(&cut)).unwrap();
    assert_eq!(
        bench.run.run(&mut bench.fake, true).unwrap(),
        Outcome::Planned(Action::RollBackFirst)
    );
    let outcome = bench.run.run(&mut bench.fake, false).unwrap();
    assert_eq!(
        outcome,
        Outcome::Kept {
            dropped: Vec::new()
        }
    );
    let stops = bench
        .fake
        .calls
        .iter()
        .filter(|call| call.starts_with("disable --now"))
        .count();
    assert_eq!(stops, 1, "one rollback, then one new install");
}

#[test]
fn u28_plan_changes_nothing_and_a_journal_that_does_not_read_is_refused() {
    let mut bench = bench(NewDaemon::Good);
    let home = snapshot(&bench.paths.home);
    let planned = bench.run.run(&mut bench.fake, true).unwrap();
    assert!(matches!(planned, Outcome::Planned(Action::Begin { .. })));
    assert!(bench.fake.calls.is_empty() && !bench.paths.own.exists());
    assert_eq!(snapshot(&bench.paths.home), home);
    std::fs::create_dir_all(&bench.paths.own).unwrap();
    std::fs::write(bench.paths.journal(), b"{\"phase\":\"kept\"").unwrap();
    let error = bench.run.run(&mut bench.fake, false).unwrap_err();
    assert!(matches!(error, BootstrapError::Journal(_)), "{error}");
}

#[test]
fn u28_rol_018_a_folder_open_to_others_or_with_no_token_is_refused_before_any_change() {
    use std::os::unix::fs::PermissionsExt as _;
    let mut bench = bench(NewDaemon::Good);
    std::fs::remove_file(bench.paths.home.join("token")).unwrap();
    let error = bench.run.run(&mut bench.fake, false).unwrap_err();
    assert!(
        error.to_string().contains("is the daemon enrolled?"),
        "{error}"
    );
    let mut bench = self::bench(NewDaemon::Good);
    std::fs::set_permissions(&bench.paths.home, std::fs::Permissions::from_mode(0o750)).unwrap();
    let error = bench.run.run(&mut bench.fake, false).unwrap_err();
    assert!(matches!(error, BootstrapError::Home(_)), "{error}");
    assert!(!bench.paths.own.exists() && bench.fake.calls.is_empty());
}

#[test]
fn u28_a_program_already_in_the_new_place_is_not_overwritten() {
    let mut bench = bench(NewDaemon::Good);
    std::fs::create_dir_all(&bench.paths.programs).unwrap();
    std::fs::write(bench.paths.current(), b"someone else's").unwrap();
    let error = bench.run.run(&mut bench.fake, false).unwrap_err();
    assert!(
        matches!(error, BootstrapError::Refused(Refusal::Occupied(_))),
        "{error}"
    );
    assert_eq!(
        std::fs::read(bench.paths.current()).unwrap(),
        b"someone else's"
    );
}

#[test]
fn u28_f6_the_program_folder_is_made_closed_and_an_open_one_is_refused() {
    let mut closed = bench(NewDaemon::Good);
    closed.run.run(&mut closed.fake, false).unwrap();
    let made = std::fs::symlink_metadata(&closed.paths.programs).unwrap();
    assert_eq!((made.uid(), made.mode() & 0o7777), (me(), 0o755));

    let mut open = bench(NewDaemon::Good);
    std::fs::create_dir_all(&open.paths.programs).unwrap();
    std::fs::set_permissions(
        &open.paths.programs,
        std::os::unix::fs::PermissionsExt::from_mode(0o777),
    )
    .unwrap();
    let error = open.run.run(&mut open.fake, false).unwrap_err();
    assert!(
        matches!(error, BootstrapError::Refused(Refusal::ProgramFolder(_))),
        "{error}"
    );
    assert!(!open.paths.current().exists());
    assert!(!open.paths.journal().exists());
    assert_eq!(open.fake.calls, Vec::<String>::new());
}
