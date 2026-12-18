//! The folder of the programs of the second unit (U28; F6 of U11): the bootstrap makes it as a
//! folder that only its owner can write, refuses one that others can write, and never overwrites
//! a program that is already in it.

use std::os::unix::fs::MetadataExt as _;

use super::machine::NewDaemon;
use super::me;
use super::run::bench;
use crate::bootstrap::legacy::Refusal;
use crate::bootstrap::run::BootstrapError;

#[test]
fn u28_a_program_already_in_the_new_place_is_not_overwritten() {
    let mut bench = bench(NewDaemon::Good);
    std::fs::create_dir_all(&bench.paths.update.programs).unwrap();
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
    let made = std::fs::symlink_metadata(&closed.paths.update.programs).unwrap();
    assert_eq!((made.uid(), made.mode() & 0o7777), (me(), 0o755));

    let mut open = bench(NewDaemon::Good);
    std::fs::create_dir_all(&open.paths.update.programs).unwrap();
    std::fs::set_permissions(
        &open.paths.update.programs,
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
