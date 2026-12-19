//! The daemon-side findings of the final U11 pass on the self-update (2026-12-18), kept as
//! regression tests: a mark of the replacement with no live trial (D1), a state that does not write
//! during a check (D2), a folder of the daemon that is missing or of root (D3a), and a check mark
//! that did not write (D5).

use std::path::Path;

use super::machine::TestMachine;
use super::{Bench, version};
use crate::update::fetch::Updates;
use crate::update::files::{self, Unread};
use crate::update::layout::Layout;
use crate::update::ledger::RESULT_FILE;
use crate::update::trial::Mark;
use crate::update::unit::REQUEST_FILE;
use crate::update::verify::ReleaseKeys;
use crate::update::watch::MARK_FILE;

const STATE_FILE: &str = "state.json";

/// D1: the mark of a replacement is written before the first state of its trial. A stop or a
/// failed write between them left the mark with no live trial for ever, so the daemon never asked
/// again. A start with no live trial removes it.
#[test]
fn rol_030_rol_032_a_mark_of_a_replacement_with_no_live_trial_is_removed() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "good", 1);
    let mut machine = TestMachine::new(&bench.layout);
    machine.fill_disk();
    let unit = bench.unit();
    assert!(
        unit.run(&mut machine).is_err(),
        "the first state does not write"
    );
    assert!(bench.layout.pending().exists());
    assert_eq!(bench.own(STATE_FILE), None);
    machine.free_disk();
    unit.run(&mut machine).unwrap();
    assert!(
        !bench.layout.pending().exists(),
        "the daemon may ask again (its decide reads this mark)"
    );
    assert_eq!(
        bench.current(),
        "good 0.2.0\n",
        "the request was taken once"
    );
    bench.stage("0.3.0", "good", 2);
    unit.run(&mut machine).unwrap();
    assert_eq!(
        bench.current(),
        "good 0.3.0\n",
        "a new request is a new try"
    );
}

/// D2: on a full disk the state of the check does not write. The watch goes on, and the rollback
/// of a version that fails to start puts the previous program back before it gives the error.
#[test]
fn rol_030_a_version_that_fails_to_start_is_rolled_back_on_a_full_disk() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "exit0", 1);
    let mut machine = TestMachine::new(&bench.layout);
    machine.disk_full_after = Some(3);
    let unit = bench.unit();
    assert!(
        unit.run(&mut machine).is_err(),
        "the state of the rollback did not write"
    );
    assert_eq!(
        bench.current(),
        "good 0.2.0\n",
        "the previous version is back all the same"
    );
    machine.free_disk();
    machine.reboot();
    unit.run(&mut machine).unwrap();
    assert_eq!(
        bench.current(),
        "good 0.2.0\n",
        "one rollback, no second rename"
    );
    assert_eq!(bench.own(RESULT_FILE).unwrap()["result"], "rolled_back");
    assert!(!bench.layout.pending().exists());
}

/// D2, for a stop by a person: the previous program goes back and the daemon stays stopped, also
/// when the state does not write.
#[test]
fn r_899_a_stop_by_a_person_on_a_full_disk_puts_the_previous_version_back() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "silent", 1);
    let mut machine = TestMachine::new(&bench.layout);
    machine.disk_full_after = Some(3);
    machine.stop_after = Some(20);
    assert!(bench.unit().run(&mut machine).is_err());
    assert_eq!(bench.current(), "good 0.2.0\n");
    assert_eq!(machine.view.active, "inactive", "the daemon stays stopped");
    assert_eq!(machine.restarts, 1, "the previous version is not started");
}

/// D3a: the daemon never makes a folder of root, so a folder of root in the place of its folder of
/// the request or of the check mark is refused (a bind that followed a link). A folder that is not
/// there (a bind that systemd skipped, `-`) holds no request and no mark.
#[test]
fn rol_010_a_folder_of_root_in_the_place_of_the_inbox_is_refused_and_a_missing_one_is_empty() {
    assert_eq!(
        files::read_hostile(Path::new("/"), "anima-no-such-file", 16),
        Err(Unread::Refused)
    );
    let root = tempfile::tempdir().unwrap();
    assert_eq!(
        files::read_hostile(&root.path().join("gone"), REQUEST_FILE, 16),
        Err(Unread::Absent)
    );
}

/// D5: a check mark that did not write is written at the next accepted push, so a good version is
/// not rolled back as `no_check`.
#[test]
fn rol_029_a_check_mark_that_did_not_write_is_written_at_the_next_accepted_push() {
    let root = tempfile::tempdir().unwrap();
    let layout = Layout::below(root.path());
    let mut updates = Updates::below(root.path(), version("0.3.0"), ReleaseKeys::new(Vec::new()));
    std::fs::create_dir_all(layout.check.parent().unwrap()).unwrap();
    std::fs::write(&layout.check, b"a file in the place of the folder").unwrap();
    let invocation = TestMachine::invocation(7);
    updates.accepted_in(&invocation);
    std::fs::remove_file(&layout.check).unwrap();
    updates.accepted_in(&invocation);
    let mark = std::fs::read(layout.check.join(MARK_FILE)).expect("a mark at the second push");
    assert_eq!(
        Mark::parse(&mark),
        Some(Mark {
            version: version("0.3.0"),
            invocation
        })
    );
}
