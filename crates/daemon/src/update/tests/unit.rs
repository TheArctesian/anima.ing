//! The second unit on each case of the U3 system-unit record, on a temporary layout.

use super::machine::{POWER_LOST, TestMachine};
use super::{Bench, program};
use crate::update::ledger::{INSTALLED_FILE, RESULT_FILE, TRIES_FILE};

fn result(bench: &Bench) -> serde_json::Value {
    let mut value = bench.own(RESULT_FILE).expect("a result");
    value.as_object_mut().unwrap().remove("at");
    value
}

#[test]
fn rol_015_rol_016_rol_017_a_good_version_is_kept_with_its_previous_version() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "good", 1);
    let mut machine = TestMachine::new(&bench.layout);
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(bench.current(), "good 0.3.0\n");
    assert_eq!(
        std::fs::read(bench.layout.previous()).unwrap(),
        program("good", "0.2.0")
    );
    assert_eq!(
        std::fs::read(bench.layout.updater()).unwrap(),
        program("good", "0.3.0")
    );
    assert_eq!(
        result(&bench),
        serde_json::json!({"version": "0.3.0", "result": "installed", "tries": 1})
    );
    assert_eq!(
        bench.own(INSTALLED_FILE).unwrap(),
        serde_json::json!({"version": "0.3.0", "previous": "0.2.0"})
    );
    assert!(!bench.layout.pending().exists(), "the replacement is over");
    assert_eq!(machine.restarts, 1, "one restart into the new version");
}

#[test]
fn rol_030_a_version_that_exits_at_once_is_rolled_back_after_3_failed_starts() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "exit0", 1);
    let mut machine = TestMachine::new(&bench.layout);
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(
        bench.current(),
        "good 0.2.0\n",
        "the previous version is back"
    );
    assert_eq!(
        std::fs::read(bench.layout.updater()).unwrap(),
        program("good", "0.2.0")
    );
    assert_eq!(
        result(&bench),
        serde_json::json!({"version": "0.3.0", "result": "rolled_back", "cause": "start_failed", "tries": 1})
    );
    assert_eq!(
        machine.view.active, "active",
        "the previous version runs again"
    );
    assert_eq!(
        bench.own(INSTALLED_FILE).unwrap(),
        serde_json::json!({"version": "0.2.0"}),
        "the installed version did not change"
    );
}

#[test]
fn rol_030_a_unit_that_systemd_put_in_failed_is_rolled_back_and_the_previous_one_starts() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "crash", 1);
    let mut machine = TestMachine::new(&bench.layout);
    machine.fails_at_start = Some(3);
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(bench.current(), "good 0.2.0\n");
    assert_eq!(result(&bench)["cause"], "start_failed");
    assert_eq!(
        machine.view.active, "active",
        "reset-failed came before the start"
    );
}

#[test]
fn rol_029_rol_030_a_version_that_never_passes_its_check_is_rolled_back_after_3_minutes() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "silent", 1);
    let mut machine = TestMachine::new(&bench.layout);
    let started = machine.now_ms;
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(bench.current(), "good 0.2.0\n");
    assert_eq!(result(&bench)["cause"], "no_check");
    let waited = machine.now_ms - started;
    assert!(
        (180_000..182_000).contains(&waited),
        "rolled back at 180 s, not {waited} ms"
    );
}

#[test]
fn rol_032_r_899_a_stop_by_a_person_leaves_the_previous_version_stopped_and_is_no_try() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "silent", 1);
    let mut machine = TestMachine::new(&bench.layout);
    machine.stop_after = Some(20);
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(
        bench.current(),
        "good 0.2.0\n",
        "the previous version is back"
    );
    assert_eq!(machine.view.active, "inactive", "the daemon stays stopped");
    assert_eq!(machine.restarts, 1, "the previous version is not started");
    assert_eq!(
        bench.own(RESULT_FILE),
        None,
        "no result: the stop is not a try"
    );
    assert_eq!(bench.own(TRIES_FILE), None, "no try is counted");
    assert!(!bench.layout.pending().exists());
}

#[test]
fn rol_030_after_a_loss_of_power_the_count_on_disk_goes_on_and_the_version_is_rolled_back() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "crash", 1);
    let mut machine = TestMachine::new(&bench.layout);
    // The first start fails; the power goes before the second.
    machine.power_lost_after = Some(20);
    let unit = bench.unit();
    let lost = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unit.run(&mut machine)));
    assert_eq!(lost.unwrap_err().downcast_ref::<&str>(), Some(&POWER_LOST));
    assert!(
        bench.layout.pending().exists(),
        "the replacement resumes at the next start"
    );
    assert_eq!(bench.current(), "crash 0.3.0\n");
    machine.reboot();
    unit.run(&mut machine).unwrap();
    assert_eq!(bench.current(), "good 0.2.0\n");
    assert_eq!(result(&bench)["cause"], "start_failed");
    let state = bench.own("state.json").unwrap();
    assert_eq!(
        state["failed"], 3,
        "the failed start before the loss counts: {state}"
    );
}

#[test]
fn rol_030_the_minutes_of_the_check_are_added_across_a_restart_of_the_machine() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "silent", 1);
    let mut machine = TestMachine::new(&bench.layout);
    // 36 s into the check, as the reboot case of U3.
    machine.power_lost_after = Some(180);
    let unit = bench.unit();
    let lost = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unit.run(&mut machine)));
    assert!(lost.is_err());
    machine.reboot();
    let resumed = machine.now_ms;
    unit.run(&mut machine).unwrap();
    assert_eq!(result(&bench)["cause"], "no_check");
    let after = machine.now_ms - resumed;
    assert!(
        (143_000..146_000).contains(&after),
        "the 36 s before the restart count: {after} ms after it"
    );
}

#[test]
fn rol_032_a_version_rolled_back_two_times_waits_for_try_again() {
    let bench = Bench::new("0.2.0");
    let mut machine = TestMachine::new(&bench.layout);
    for id in 1..=2 {
        bench.stage("0.3.0", "exit0", id);
        bench.unit().run(&mut machine).unwrap();
        assert_eq!(result(&bench)["tries"], id);
    }
    bench.stage("0.3.0", "good", 3);
    let restarts = machine.restarts;
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(
        machine.restarts, restarts,
        "a third try waits for the operator"
    );
    assert_eq!(bench.current(), "good 0.2.0\n");
    bench.ask("0.3.0", true, 4);
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(bench.current(), "good 0.3.0\n", "Try again counts from 0");
    assert_eq!(result(&bench)["tries"], 1);
}

#[test]
fn rol_031_the_previous_version_that_the_hub_tells_is_put_back_and_reported_as_asked() {
    let bench = Bench::new("0.2.0");
    let mut machine = TestMachine::new(&bench.layout);
    bench.stage("0.3.0", "good", 1);
    bench.unit().run(&mut machine).unwrap();
    bench.stage("0.2.0", "good", 2);
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(bench.current(), "good 0.2.0\n");
    assert_eq!(
        result(&bench),
        serde_json::json!({"version": "0.3.0", "result": "rolled_back", "cause": "asked", "tries": 1})
    );
    assert_eq!(
        bench.own(INSTALLED_FILE).unwrap(),
        serde_json::json!({"version": "0.2.0", "previous": "0.3.0"})
    );
}

#[test]
fn rol_015_the_second_unit_takes_one_request_once() {
    let bench = Bench::new("0.2.0");
    let mut machine = TestMachine::new(&bench.layout);
    bench.stage("0.3.0", "exit0", 1);
    bench.unit().run(&mut machine).unwrap();
    let restarts = machine.restarts;
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(
        machine.restarts, restarts,
        "the same request, at the next start of the machine"
    );
    assert_eq!(result(&bench)["tries"], 1);
}

#[test]
fn rol_028_a_machine_set_off_takes_no_request() {
    let bench = Bench::new("0.2.0");
    std::fs::write(bench.layout.off(), b"").unwrap();
    bench.stage("0.3.0", "good", 1);
    let mut machine = TestMachine::new(&bench.layout);
    bench.unit().run(&mut machine).unwrap();
    assert_eq!(bench.current(), "good 0.2.0\n");
    assert_eq!(machine.restarts, 0);
}

/// Found by the VM run of U6-daemon: a failed try must leave the previous version that the
/// machine had before it, not a second copy of the program (ROL-017).
#[test]
fn rol_017_a_failed_try_keeps_the_previous_version_that_the_machine_had() {
    let bench = Bench::new("0.2.0");
    bench.stage("0.3.0", "good", 1);
    bench
        .unit()
        .run(&mut TestMachine::new(&bench.layout))
        .unwrap();
    bench.stage("0.4.0", "exit0", 2);
    bench
        .unit()
        .run(&mut TestMachine::new(&bench.layout))
        .unwrap();
    assert_eq!(bench.current(), "good 0.3.0\n", "0.4.0 is rolled back");
    assert_eq!(
        std::fs::read(bench.layout.previous()).unwrap(),
        program("good", "0.2.0"),
        "the previous version is still 0.2.0"
    );
    assert!(!bench.layout.older().exists(), "nothing is left aside");
    assert_eq!(
        bench.own(INSTALLED_FILE).unwrap(),
        serde_json::json!({"version": "0.3.0", "previous": "0.2.0"})
    );
    bench.stage("0.4.0", "good", 3);
    bench
        .unit()
        .run(&mut TestMachine::new(&bench.layout))
        .unwrap();
    assert_eq!(
        std::fs::read(bench.layout.previous()).unwrap(),
        program("good", "0.3.0")
    );
    assert!(
        !bench.layout.older().exists(),
        "a pass keeps one previous version only"
    );
}
