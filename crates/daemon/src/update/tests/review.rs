//! The findings of the U11 security review of the second unit (2026-12-18), kept as regression
//! tests: a stop in the window of a rollback (F1), an updater that a rollback would lower (F2), and
//! a hostile file with a second name (F3).

use super::machine::{POWER_LOST, TestMachine};
use super::{Bench, program};
use crate::update::files;
use crate::update::ledger::{RESULT_FILE, TRIES_FILE};
use crate::update::unit::STAGED_FILE;

const STATE_FILE: &str = "state.json";

/// 0.2.0, then 0.3.0 installed, then a silent 0.4.0 in its check when the power goes, 4 s in.
fn power_lost_in_the_check_of_0_4_0() -> (Bench, TestMachine) {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "good", 1);
    bench
        .unit()
        .run(&mut TestMachine::new(&bench.layout))
        .unwrap();
    bench.stage("0.4.0", "silent", 2);
    let mut machine = TestMachine::new(&bench.layout);
    machine.power_lost_after = Some(20);
    let unit = bench.unit();
    let lost = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unit.run(&mut machine)));
    assert_eq!(lost.unwrap_err().downcast_ref::<&str>(), Some(&POWER_LOST));
    assert_eq!(bench.current(), "silent 0.4.0\n");
    assert!(bench.layout.older().exists(), "0.2.0 is kept aside");
    (bench, machine)
}

/// Writes the state of the trial as the second unit saves it just before the rename.
fn save_rolled_back(bench: &Bench, ending: Option<&str>) {
    let mut state = bench.own(STATE_FILE).unwrap();
    state["phase"] = "rolled_back".into();
    state["ending"] = ending.into();
    std::fs::write(
        bench.layout.own.join(STATE_FILE),
        serde_json::to_vec(&state).unwrap(),
    )
    .unwrap();
}

fn previous(bench: &Bench) -> Vec<u8> {
    std::fs::read(bench.layout.previous()).unwrap()
}

/// F1: the rename of a rollback before its state was on disk (the order of the reviewed code).
/// The older version must not be put at the name of the previous one while 0.4.0 is in its check.
#[test]
fn rol_017_rol_030_a_stop_after_the_rename_of_a_rollback_rolls_back_once() {
    let (bench, mut machine) = power_lost_in_the_check_of_0_4_0();
    files::link_over(&bench.layout.previous(), &bench.layout.current()).unwrap();
    machine.reboot();
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(bench.current(), "good 0.3.0\n", "one rollback, to 0.3.0");
    assert_eq!(previous(&bench), program("good", "0.2.0"));
    assert!(!bench.layout.older().exists());
    assert_eq!(bench.own(RESULT_FILE).unwrap()["cause"], "no_check");
}

/// F1: the state says `RolledBack` and the power went before the rename: the rename is done at
/// the restart.
#[test]
fn rol_030_a_stop_between_the_state_and_the_rename_of_a_rollback_does_the_rename() {
    let (bench, mut machine) = power_lost_in_the_check_of_0_4_0();
    save_rolled_back(&bench, Some("no_check"));
    machine.reboot();
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(bench.current(), "good 0.3.0\n");
    assert_eq!(previous(&bench), program("good", "0.2.0"));
    assert!(!bench.layout.older().exists());
    assert_eq!(bench.own(RESULT_FILE).unwrap()["cause"], "no_check");
}

/// F1: the rename and the return of the older version were done, the end of the trial was not:
/// the second pass changes no program.
#[test]
fn rol_017_a_rollback_resumed_after_its_rename_changes_no_program() {
    let (bench, mut machine) = power_lost_in_the_check_of_0_4_0();
    save_rolled_back(&bench, Some("no_check"));
    let layout = &bench.layout;
    files::link_over(&layout.previous(), &layout.current()).unwrap();
    files::link_over(&layout.older(), &layout.previous()).unwrap();
    files::remove(&layout.older()).unwrap();
    machine.reboot();
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(bench.current(), "good 0.3.0\n", "not the older 0.2.0");
    assert_eq!(previous(&bench), program("good", "0.2.0"));
}

/// F1, in the order of a stop by a person: resumed, the previous version is back and stays
/// stopped, and no try is counted (R-899).
#[test]
fn r_899_a_stop_by_a_person_resumed_before_its_rename_leaves_the_daemon_stopped() {
    let (bench, mut machine) = power_lost_in_the_check_of_0_4_0();
    let tries = bench.own(TRIES_FILE);
    save_rolled_back(&bench, None);
    machine.reboot();
    let restarts = machine.restarts;
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(bench.current(), "good 0.3.0\n");
    assert_eq!(previous(&bench), program("good", "0.2.0"));
    assert_eq!(
        machine.restarts, restarts,
        "the previous version is not started"
    );
    assert_eq!(bench.own(TRIES_FILE), tries, "no try is counted");
    assert!(!bench.layout.pending().exists());
}

/// F2: the daemon can ask for a rollback and write its own check mark, so a rollback must not make
/// the root unit run a lower version (ROL-015, ROL-031). A higher version still raises it.
#[test]
fn rol_015_rol_031_a_rollback_never_lowers_the_updater() {
    let bench = Bench::new("0.2.0");
    let mut machine = TestMachine::new(&bench.layout);
    bench.stage("0.3.0", "good", 1);
    bench.unit().run(&mut machine).unwrap();
    bench.stage("0.2.0", "good", 2);
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(bench.current(), "good 0.2.0\n", "the rollback is done");
    assert_eq!(
        std::fs::read(bench.layout.updater()).unwrap(),
        program("good", "0.3.0"),
        "the updater stays 0.3.0"
    );
    bench.stage("0.4.0", "good", 3);
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(
        std::fs::read(bench.layout.updater()).unwrap(),
        program("good", "0.4.0")
    );
}

/// F3: a file of the inbox that is a second name of a file outside it is refused (ROL-010).
#[test]
fn rol_010_a_staged_file_hard_linked_from_outside_the_inbox_is_refused() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "good", 1);
    let outside = bench.layout.programs.parent().unwrap().join("outside");
    std::fs::write(&outside, program("good", "0.3.0")).unwrap();
    let staged = bench.layout.inbox.join(STAGED_FILE);
    std::fs::remove_file(&staged).unwrap();
    std::fs::hard_link(&outside, &staged).unwrap();
    let mut machine = TestMachine::new(&bench.layout);
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(bench.current(), "good 0.2.0\n", "nothing is installed");
    assert_eq!(machine.restarts, 0);
    let result = bench.own(RESULT_FILE).unwrap();
    assert_eq!(
        (result["result"].as_str(), result["cause"].as_str()),
        (Some("refused"), Some("file_mismatch"))
    );
}
