//! The U11 review of U28 (S1 to S5): each test states what the code must do; each failed on
//! 18f805457 and stays as a test of the correction.

use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};

use release_record::{Database, FORMAT, File, Program, Record, Target};

use super::machine::NewDaemon;
use super::run::bench;
use super::{NEW_PROGRAM, key, version};
use crate::bootstrap::journal::{self, Phase};
use crate::bootstrap::layout::DAEMON_UNIT;
use crate::bootstrap::legacy::{self, Found};
use crate::bootstrap::run::Outcome;
use crate::update::ReleaseKeys;

/// R1: a rollback must put the legacy unit back with its own mode, not 0644.
#[test]
fn review_r1_a_rollback_keeps_the_mode_of_the_legacy_unit() {
    let mut bench = bench(NewDaemon::Silent);
    let unit = bench.paths.unit(DAEMON_UNIT);
    std::fs::set_permissions(&unit, std::fs::Permissions::from_mode(0o600)).unwrap();
    let outcome = bench.run.run(&mut bench.fake, false).unwrap();
    assert!(matches!(outcome, Outcome::RolledBack(_)));
    assert_eq!(unit.metadata().unwrap().mode() & 0o777, 0o600);
}

/// R2: a crash between the journal and the copy of the legacy unit must not put back the copy of
/// an older run.
#[test]
fn review_r2_a_cut_run_never_puts_back_the_legacy_copy_of_an_older_run() {
    let mut bench = bench(NewDaemon::Silent);
    // Run A rolls back; its copy of the legacy unit stays.
    assert!(matches!(
        bench.run.run(&mut bench.fake, false).unwrap(),
        Outcome::RolledBack(_)
    ));
    // The operator moves the legacy program and edits the unit.
    let unit = bench.paths.unit(DAEMON_UNIT);
    let edited = std::fs::read_to_string(&unit)
        .unwrap()
        .replace("/usr/local/bin/anima-daemon", "/opt/anima/anima-daemon");
    std::fs::write(&unit, &edited).unwrap();
    // Run B writes its journal (Installing) and stops before `keep_legacy_unit`.
    let mut cut = journal::parse(&std::fs::read(bench.paths.journal()).unwrap()).unwrap();
    cut.phase = Phase::Installing;
    std::fs::write(bench.paths.journal(), journal::render(&cut)).unwrap();
    // Run C rolls back first, then runs; the new daemon fails again.
    let _ = bench.run.run(&mut bench.fake, false);
    assert_eq!(std::fs::read_to_string(&unit).unwrap(), edited);
}

/// R3 (ROL-012): a release lower than the program that runs the bootstrap (a nightly 0.0.N on a
/// stable machine) must be refused.
#[test]
fn review_r3_a_lower_version_is_refused() {
    let mut bench = bench(NewDaemon::Good);
    let low = version("0.0.7");
    let record = Record {
        format: FORMAT,
        version: low,
        commit: "0123456789abcdef0123456789abcdef01234567".to_owned(),
        target: Target::LinuxX8664,
        replaces_from: version("0.0.0"),
        database: Database::Compatible,
        files: vec![File::of(Program::Daemon, NEW_PROGRAM)],
    };
    let secret = key();
    let (bytes, signature) = release_record::sign(&record, &secret, 1_800_000_000).unwrap();
    let folder = &bench.run.release.folder;
    std::fs::write(folder.join("release-record.json"), bytes).unwrap();
    std::fs::write(folder.join("release-record.json.sig"), signature).unwrap();
    bench.run.keys = ReleaseKeys::new(vec![secret.public_key()]);
    bench.run.release.version = low;
    bench.fake.version = "0.0.7".to_owned();
    let outcome = bench.run.run(&mut bench.fake, false);
    assert!(
        outcome.is_err(),
        "0.0.7 is lower than this program ({}), yet: {outcome:?}",
        env!("CARGO_PKG_VERSION")
    );
}

/// R4: a drop-in that sets `ExecStart=` overrides the new unit too, so the bootstrap must refuse it
/// instead of installing a unit that systemd does not run.
#[test]
fn review_r4_a_drop_in_with_exec_start_is_refused() {
    let bench = bench(NewDaemon::Good);
    let base = std::fs::read_to_string(bench.paths.unit(DAEMON_UNIT)).unwrap();
    let drop_in = "[Service]\nExecStart=\nExecStart=/usr/local/bin/anima-daemon run\n";
    let facts = legacy::read_unit(&base).with(legacy::read_unit(drop_in));
    let found = legacy::classify(Some(&facts), &bench.paths, false, &[]);
    assert!(matches!(found, Found::Refused(_)), "{found:?}");
}

/// R5: `Environment=` (empty) resets each variable in systemd, and `UnsetEnvironment=` removes
/// one: the daemon then has no `ANIMA_DAEMON_HOME`, and the bootstrap must not read the home as set.
#[test]
fn review_r5_a_reset_of_the_environment_is_not_read_as_the_home() {
    let bench = bench(NewDaemon::Good);
    let base = std::fs::read_to_string(bench.paths.unit(DAEMON_UNIT)).unwrap();
    for drop_in in [
        "[Service]\nEnvironment=\n",
        "[Service]\nUnsetEnvironment=ANIMA_DAEMON_HOME\n",
        "[Service]\nEnvironmentFile=/etc/anima/elsewhere.env\n",
    ] {
        let facts = legacy::read_unit(&base).with(legacy::read_unit(drop_in));
        let found = legacy::classify(Some(&facts), &bench.paths, false, &[]);
        assert!(matches!(found, Found::Refused(_)), "{drop_in:?}: {found:?}");
    }
}
