//! The pure rules of the check (ROL-029, ROL-030, R-899), with the time as a parameter.

use crate::update::trial::{Ending, Kind, Mark, Moment, Trial, Verdict, View};

fn at(now_ms: u64) -> Moment<'static> {
    Moment {
        now_ms,
        boot: "boot-1",
        shutting_down: false,
    }
}

fn view(invocation: &str, active: &str, sub: &str) -> View {
    View {
        invocation: invocation.to_owned(),
        active: active.to_owned(),
        sub: sub.to_owned(),
        result: "success".to_owned(),
    }
}

fn trial() -> Trial {
    let versions = ("0.3.0".parse().unwrap(), "0.2.0".parse().unwrap());
    Trial::begin(Kind::Update, versions, &"1".repeat(32), at(0))
}

fn mark(invocation: &str) -> Mark {
    Mark {
        version: "0.3.0".parse().unwrap(),
        invocation: invocation.to_owned(),
    }
}

#[test]
fn rol_030_systemctl_show_reads_by_name_and_leaves_other_lines() {
    let text = "Result=success\nInvocationID=abc\nNRestarts=4\nActiveState=active\nSubState=running\nbroken";
    assert_eq!(View::parse(text), view("abc", "active", "running"));
}

#[test]
fn rol_029_only_a_mark_of_the_new_version_and_of_the_start_that_runs_passes() {
    let new = "2".repeat(32);
    let mut trial = trial();
    let running = view(&new, "active", "running");
    assert_eq!(trial.step(&running, None, at(200)), None);
    assert_eq!(
        trial.step(&running, Some(&mark(&"1".repeat(32))), at(400)),
        None,
        "the old start"
    );
    let old = Mark {
        version: "0.2.0".parse().unwrap(),
        invocation: new.clone(),
    };
    assert_eq!(
        trial.step(&running, Some(&old), at(600)),
        None,
        "the old version"
    );
    assert_eq!(
        trial.step(&running, Some(&mark(&new)), at(800)),
        Some(Verdict::Passed)
    );
}

#[test]
fn rol_030_three_starts_that_end_with_no_check_roll_back() {
    let mut trial = trial();
    for (number, now) in [(2, 200), (3, 10_200), (4, 20_200)] {
        let invocation = format!("{number:032x}");
        let verdict = trial.step(
            &view(&invocation, "activating", "auto-restart"),
            None,
            at(now),
        );
        if number < 4 {
            assert_eq!(verdict, None, "start {number}");
        } else {
            assert_eq!(verdict, Some(Verdict::RollBack(Ending::StartFailed)));
        }
    }
    assert_eq!((trial.starts, trial.failed), (3, 3));
}

#[test]
fn rol_030_a_unit_in_failed_rolls_back_at_once() {
    let mut trial = trial();
    let failed = view(&"2".repeat(32), "failed", "failed");
    assert_eq!(
        trial.step(&failed, None, at(200)),
        Some(Verdict::RollBack(Ending::StartFailed))
    );
}

#[test]
fn rol_030_the_time_counts_only_while_the_machine_runs() {
    let mut trial = trial();
    let running = view(&"2".repeat(32), "active", "running");
    assert_eq!(trial.step(&running, None, at(100_000)), None);
    let after = Moment {
        now_ms: 5_000,
        boot: "boot-2",
        shutting_down: false,
    };
    trial.tick(after);
    assert_eq!(
        trial.elapsed_ms, 100_000,
        "the time of the restart does not count"
    );
    let later = Moment {
        now_ms: 85_000,
        ..after
    };
    assert_eq!(
        trial.step(&running, None, later),
        Some(Verdict::RollBack(Ending::NoCheck)),
        "100 s + 80 s = 180 s"
    );
}

#[test]
fn r_899_a_stop_by_a_person_is_seen_after_2_seconds_and_a_shutdown_is_not_one() {
    let new = "2".repeat(32);
    let mut trial = trial();
    trial.step(&view(&new, "active", "running"), None, at(200));
    let stopped = view(&new, "inactive", "dead");
    let mut shutdown = trial.clone();
    assert_eq!(trial.step(&stopped, None, at(400)), None);
    assert_eq!(trial.step(&stopped, None, at(2_200)), None);
    assert_eq!(
        trial.step(&stopped, None, at(2_400)),
        Some(Verdict::LeftStopped)
    );
    let stopping = |now_ms| Moment {
        now_ms,
        boot: "boot-1",
        shutting_down: true,
    };
    assert_eq!(shutdown.step(&stopped, None, stopping(400)), None);
    assert_eq!(
        shutdown.step(&stopped, None, stopping(5_000)),
        None,
        "the machine shuts down"
    );
}

#[test]
fn rol_030_a_stopped_unit_before_the_first_start_is_the_start_of_the_machine() {
    let mut trial = trial();
    let dead = View {
        active: "inactive".to_owned(),
        sub: "dead".to_owned(),
        ..View::default()
    };
    for now in [200, 2_400, 5_000] {
        assert_eq!(trial.step(&dead, None, at(now)), None);
    }
}

#[test]
fn rol_029_a_mark_reads_only_in_its_exact_form() {
    let good = mark(&"a".repeat(32));
    assert_eq!(Mark::parse(good.text().as_bytes()), Some(good));
    for raw in [
        "0.3.0 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_owned(),
        "0.3.0 AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n".to_owned(),
        "0.3.0 aaaa\n".to_owned(),
        "0.3.0  aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n".to_owned(),
        "03.0 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n".to_owned(),
        format!("0.3.0 {}\n", "a".repeat(200)),
    ] {
        assert_eq!(Mark::parse(raw.as_bytes()), None, "{raw:?}");
    }
}
