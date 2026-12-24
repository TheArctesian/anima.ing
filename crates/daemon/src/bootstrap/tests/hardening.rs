//! The corrections of the U11 review of U28 that `review.rs` does not hold: the fetch process
//! without a terminal and with a deadline (S1), the version and channel rule (S2), the enabled
//! state and the checked copy of the legacy unit (S3, S4) and the checks of S6.

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use super::machine::NewDaemon;
use super::run::bench;
use super::version;
use crate::bootstrap::command::remote;
use crate::bootstrap::files;
use crate::bootstrap::journal::{self, Phase};
use crate::bootstrap::layout::DAEMON_UNIT;
use crate::bootstrap::legacy::Refusal;
use crate::bootstrap::release::account::leave_terminal;
use crate::bootstrap::release::fetched::wait_within;
use crate::bootstrap::release::{ReleaseError, admits};
use crate::bootstrap::rollback::RollbackError;
use crate::bootstrap::run::{BootstrapError, Outcome};

/// The variable that makes [`u28_s1_child_without_a_terminal`] do its work.
const CHILD: &str = "U28_TEST_CHILD_TERMINAL";

/// S1: the fetch process starts a session of its own first, so it has no controlling terminal and
/// `/dev/tty` does not open (ENXIO). The test runs in a new process of this test program, which is
/// not the leader of its process group.
#[test]
fn u28_s1_the_fetch_process_has_no_terminal() {
    let status = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "bootstrap::tests::hardening::u28_s1_child_without_a_terminal",
            "--ignored",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
#[ignore = "the child of u28_s1_the_fetch_process_has_no_terminal"]
fn u28_s1_child_without_a_terminal() {
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    leave_terminal().unwrap();
    let opened = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty");
    assert_eq!(opened.unwrap_err().raw_os_error(), Some(6), "ENXIO");
    // Field 7 of /proc/self/stat is the terminal of the process: 0 for none.
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap();
    let after_name = &stat[stat.rfind(')').unwrap() + 2..];
    assert_eq!(after_name.split(' ').nth(4), Some("0"), "{stat}");
}

/// S1: root stops a fetch process that does not end by the deadline, also one that the account
/// stopped with SIGSTOP, so root never waits with the lock held.
#[test]
fn u28_s1_a_stopped_fetch_process_is_ended_at_the_deadline() {
    let mut process = Command::new("sleep").arg("30").spawn().unwrap();
    let pid = rustix::process::Pid::from_raw(process.id().cast_signed()).unwrap();
    rustix::process::kill_process(pid, rustix::process::Signal::STOP).unwrap();
    let start = Instant::now();
    let status = wait_within(
        &mut process,
        Duration::from_millis(300),
        Duration::from_millis(20),
    )
    .unwrap();
    assert_eq!(status, None);
    assert!(start.elapsed() < Duration::from_secs(10));
    assert!(process.try_wait().is_err() || process.try_wait().unwrap().is_some());
    let mut quick = Command::new("true").spawn().unwrap();
    let status = wait_within(
        &mut quick,
        Duration::from_secs(10),
        Duration::from_millis(20),
    );
    assert!(status.unwrap().unwrap().success());
}

/// S2: the bootstrap never installs a lower version and never changes the channel.
#[test]
fn u28_s2_a_lower_version_or_the_other_channel_is_refused() {
    let lower = |result: Result<(), ReleaseError>| matches!(result, Err(ReleaseError::Lower));
    let other = |result: Result<(), ReleaseError>| matches!(result, Err(ReleaseError::Channel));
    let stable = version("0.8.26");
    assert!(admits(version("0.8.26"), false, stable, None).is_ok());
    assert!(admits(version("0.9.0"), false, stable, None).is_ok());
    assert!(lower(admits(version("0.8.25"), false, stable, None)));
    assert!(lower(admits(version("0.0.7"), true, stable, None)));
    assert!(other(admits(version("0.9.0"), true, stable, None)));
    let nightly = version("0.0.40");
    assert!(admits(version("0.0.41"), true, nightly, None).is_ok());
    assert!(lower(admits(version("0.0.39"), true, nightly, None)));
    assert!(other(admits(version("0.8.26"), false, nightly, None)));
}

/// S3: a rollback gives the legacy unit back its enabled state.
#[test]
fn u28_s3_a_disabled_legacy_unit_is_disabled_again_after_a_rollback() {
    let mut bench = bench(NewDaemon::Silent);
    bench.fake.enabled = false;
    let outcome = bench.run.run(&mut bench.fake, false).unwrap();
    assert!(matches!(outcome, Outcome::RolledBack(_)));
    assert!(!bench.fake.enabled);
    assert!(bench.fake.calls.contains(&format!("disable {DAEMON_UNIT}")));
    // The copy of the legacy unit is gone once the journal says "rolled back".
    assert!(!bench.paths.legacy_unit().exists());
}

/// S4: a rollback refuses a copy of the legacy unit that is not the copy that its journal names.
#[test]
fn u28_s4_a_changed_copy_of_the_legacy_unit_is_not_put_back() {
    let mut bench = bench(NewDaemon::Good);
    assert!(matches!(
        bench.run.run(&mut bench.fake, false).unwrap(),
        Outcome::Kept { .. }
    ));
    let new_unit = std::fs::read(bench.paths.unit(DAEMON_UNIT)).unwrap();
    let mut cut = journal::parse(&std::fs::read(bench.paths.journal()).unwrap()).unwrap();
    cut.phase = Phase::Checking;
    std::fs::write(bench.paths.journal(), journal::render(&cut)).unwrap();
    let copy = std::fs::read_to_string(bench.paths.legacy_unit()).unwrap();
    std::fs::write(
        bench.paths.legacy_unit(),
        copy.replace("run", "run --other"),
    )
    .unwrap();
    let refused = bench.run.run(&mut bench.fake, false);
    assert!(
        matches!(
            refused,
            Err(BootstrapError::Rollback(RollbackError::Step(step))) if step.contains("not the one of this run")
        ),
        "{refused:?}"
    );
    assert_eq!(
        std::fs::read(bench.paths.unit(DAEMON_UNIT)).unwrap(),
        new_unit
    );
}

/// S6: the bootstrap's own folder must be closed to each other account, and a refusal there
/// leaves no file of the layout.
#[test]
fn u28_s6_an_open_folder_of_the_bootstrap_is_refused_before_any_change() {
    let mut bench = bench(NewDaemon::Good);
    std::fs::create_dir_all(&bench.paths.own).unwrap();
    std::fs::set_permissions(&bench.paths.own, std::fs::Permissions::from_mode(0o755)).unwrap();
    let legacy = std::fs::read(bench.paths.unit(DAEMON_UNIT)).unwrap();
    let refused = bench.run.run(&mut bench.fake, false);
    assert!(
        matches!(refused, Err(BootstrapError::Refused(Refusal::OwnFolder(_)))),
        "{refused:?}"
    );
    assert!(!bench.paths.update.programs.exists());
    assert!(!bench.paths.journal().exists());
    assert_eq!(
        std::fs::read(bench.paths.unit(DAEMON_UNIT)).unwrap(),
        legacy
    );
    assert!(
        bench
            .fake
            .calls
            .iter()
            .all(|call| call.starts_with("is-enabled"))
    );
}

/// S6: `--plan` makes no folder and no file.
#[test]
fn u28_s6_a_plan_makes_nothing() {
    let mut bench = bench(NewDaemon::Good);
    let outcome = bench.run.run(&mut bench.fake, true).unwrap();
    assert!(matches!(outcome, Outcome::Planned(_)));
    assert!(!bench.paths.own.exists());
    assert!(!bench.paths.update.programs.exists());
    assert_eq!(bench.fake.calls, Vec::<String>::new());
}

/// S6: a folder that another account can write, above the program folder, is refused; the sticky
/// `/tmp` is not such a folder.
#[test]
fn u28_s6_a_folder_above_that_another_account_can_write_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let open = root.path().join("open");
    std::fs::create_dir(&open).unwrap();
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o777)).unwrap();
    assert!(!files::closed_path(&open.join("lib/anima-daemon")));
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o1777)).unwrap();
    assert!(files::closed_path(&open.join("lib/anima-daemon")));
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(files::closed_path(&open.join("lib/anima-daemon")));
}

/// S6: the user-unit scan does not read a home on a file system of the network or of FUSE.
#[test]
fn u28_s6_a_home_on_the_network_is_not_read() {
    let mounts = "\
22 1 259:2 / / rw,relatime shared:1 - ext4 /dev/nvme0n1p2 rw
40 22 0:41 / /home rw,relatime shared:20 - nfs4 server:/home rw,vers=4.2
41 22 0:42 / /srv/auto rw,relatime shared:21 - autofs systemd-1 rw,fd=50
42 22 0:43 / /mnt/my\\040disk rw,relatime shared:22 - fuse.sshfs ada@far: rw
";
    assert!(remote(mounts, Path::new("/home/ada")));
    assert!(remote(mounts, Path::new("/srv/auto/bob")));
    assert!(remote(mounts, Path::new("/mnt/my disk/eve")));
    assert!(!remote(mounts, Path::new("/home2/ada")));
    assert!(!remote(mounts, Path::new("/var/lib/anima-daemon")));
    assert!(!remote("", Path::new("/home/ada")));
}
