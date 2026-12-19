use super::{NEW, OLD, at, machine, release, rolled_back, tried, updated, version, with_said};
use crate::fleet::rollout::{
    Aim, Cause, Instruction, Machine, Outcome, Phase, Planned, Reach, Release, Step, Target,
    aiming, instruction, next_hop,
};

const MIDDLE: &str = "0.2.9";

/// The aim of a rollout of 0.3.0, after a "Try again" of 0.3.0 when `again`.
fn forward(again: bool) -> Aim {
    Aim::Forward {
        version: version(NEW),
        press: again.then(|| version(NEW)),
    }
}

const BACK: Aim = Aim::Back { press: None };

fn told(machine: &Machine, again: bool) -> Option<Instruction> {
    instruction(machine, forward(again), &[release(NEW, "0.1.0")])
}

fn tell(text: &str, again: bool) -> Instruction {
    Instruction {
        version: version(text),
        again,
    }
}

#[test]
fn the_hub_tells_the_version_until_the_machine_has_it() {
    assert_eq!(told(&machine(1), false), Some(tell(NEW, false)));
    assert_eq!(told(&updated(machine(1), NEW), false), None);
    let mut checking = machine(1);
    checking.installed = Some(version(NEW));
    assert_eq!(told(&checking, false), None);
}

#[test]
fn rol_028_the_hub_tells_nothing_to_a_machine_that_is_held_set_off_or_has_no_update_function() {
    let mut held = machine(1);
    held.held = true;
    assert_eq!(told(&held, false), None);
    assert_eq!(
        told(&with_said(machine(1), |said| said.switch_on = false), false),
        None
    );
    let mut old_daemon = machine(1);
    old_daemon.said = None;
    assert_eq!(told(&old_daemon, false), None);
    let mut ended = machine(1);
    ended.reach = Reach::TokenEnded;
    assert_eq!(told(&ended, false), None);
}

#[test]
fn rol_028_a_busy_machine_gets_the_version_and_starts_by_itself_later() {
    assert_eq!(
        told(&with_said(machine(1), |said| said.busy = true), false),
        Some(tell(NEW, false))
    );
}

#[test]
fn rol_045_after_one_rollback_the_hub_gives_the_update_one_more_time() {
    assert_eq!(
        told(&rolled_back(machine(1), NEW, 1), false),
        Some(tell(NEW, false))
    );
}

#[test]
fn rol_032_after_the_second_rollback_the_hub_tells_nothing_until_try_again() {
    let twice = rolled_back(machine(1), NEW, 2);
    assert_eq!(told(&twice, false), None);
    assert_eq!(told(&twice, true), Some(tell(NEW, true)));
}

#[test]
fn rol_011_a_refused_release_is_not_told_again_until_try_again() {
    let refused = tried(machine(1), NEW, Outcome::Refused(Cause::FileMismatch), 1);
    assert_eq!(told(&refused, false), None);
    assert_eq!(told(&refused, true), Some(tell(NEW, true)));
}

#[test]
fn a_try_of_a_different_version_does_not_end_the_tries_of_this_one() {
    assert_eq!(
        told(&rolled_back(machine(1), "0.2.8", 2), false),
        Some(tell(NEW, false))
    );
}

#[test]
fn rol_041_a_machine_goes_to_the_newest_release_directly_when_the_record_permits() {
    let held = [release(MIDDLE, "0.1.0"), release(NEW, OLD)];
    assert_eq!(
        next_hop(version(OLD), Target::LinuxX8664, version(NEW), &held),
        Some(version(NEW))
    );
}

#[test]
fn rol_041_the_hub_gives_the_releases_between_in_order_when_the_newest_cannot_replace_the_version()
{
    let held = [release(MIDDLE, "0.1.0"), release(NEW, MIDDLE)];
    assert_eq!(
        instruction(&machine(1), forward(false), &held),
        Some(tell(MIDDLE, false))
    );
    let mut between = machine(1);
    between.installed = Some(version(MIDDLE));
    assert_eq!(
        instruction(&between, forward(false), &held),
        Some(tell(NEW, false))
    );
    assert_eq!(
        instruction(&rolled_back(machine(1), MIDDLE, 2), forward(false), &held),
        None
    );
}

#[test]
fn rol_041_no_version_is_told_when_no_held_release_can_replace_the_installed_one() {
    let linux = Target::LinuxX8664;
    assert_eq!(
        next_hop(version(OLD), linux, version(NEW), &[release(NEW, MIDDLE)]),
        None
    );
    assert_eq!(
        next_hop(
            version(OLD),
            linux,
            version(NEW),
            &[release(MIDDLE, "0.1.0")]
        ),
        None
    );
    assert_eq!(
        next_hop(version(NEW), linux, version(NEW), &[release(NEW, "0.1.0")]),
        None
    );
    assert_eq!(
        next_hop(
            version("0.3.1"),
            linux,
            version(NEW),
            &[release(NEW, "0.1.0")]
        ),
        None
    );
    let for_mac = Release {
        target: Target::DarwinUniversal,
        ..release(NEW, "0.1.0")
    };
    assert_eq!(
        next_hop(version(OLD), linux, version(NEW), &[for_mac]),
        None
    );
}

#[test]
fn rol_031_roll_back_tells_the_previous_version_until_the_machine_has_it() {
    let after = with_said(updated(machine(1), NEW), |said| {
        said.previous = Some(version(OLD));
    });
    assert_eq!(instruction(&after, BACK, &[]), Some(tell(OLD, false)));
    assert_eq!(instruction(&updated(machine(1), NEW), BACK, &[]), None);
    let back = with_said(machine(1), |said| said.previous = Some(version(OLD)));
    assert_eq!(instruction(&back, BACK, &[]), None);
}

#[test]
fn rol_032_a_rollback_that_the_hub_asked_for_spends_no_try() {
    let asked = tried(machine(1), NEW, Outcome::RolledBack(Cause::Asked), 2);
    assert_eq!(told(&asked, false), Some(tell(NEW, false)));
}

/// What a rollout of 0.3.0 in `phase`, whose step for the machine started, tells it after a "Try
/// again" of `press`.
fn told_after(
    machine: &Machine,
    phase: Phase,
    press: &str,
    held: &[Release],
) -> Option<Instruction> {
    let planned = [Planned {
        version: version(NEW),
        phase,
        steps: vec![Step {
            machines: vec![machine.device],
            started_at: Some(at(0)),
            good_at: None,
        }],
    }];
    let aim = aiming(
        machine.device,
        machine.installed,
        Some(version(press)),
        &planned,
    )
    .aim?;
    instruction(machine, aim, held)
}

/// U11 final pass H2 (ROL-032, ROL-041): "Try again" of a release between, which rolled back twice.
#[test]
fn rol_032_try_again_tells_a_release_between_again() {
    let held = [release(MIDDLE, "0.1.0"), release(NEW, MIDDLE)];
    let twice = rolled_back(machine(1), MIDDLE, 2);
    assert_eq!(
        told_after(&twice, Phase::Running, MIDDLE, &held),
        Some(tell(MIDDLE, true))
    );
    assert_eq!(
        told_after(&twice, Phase::Running, NEW, &held),
        None,
        "a press for a different version changes nothing"
    );
}

/// U11 final pass H2 (ROL-031, ROL-032): "Try again" of the previous version that a machine
/// refused after "Roll back".
#[test]
fn rol_031_try_again_tells_a_refused_previous_version_again() {
    let refused = tried(
        updated(machine(1), NEW),
        OLD,
        Outcome::Refused(Cause::FetchFailed),
        1,
    );
    let back = with_said(refused, |said| said.previous = Some(version(OLD)));
    assert_eq!(
        told_after(&back, Phase::RolledBack, OLD, &[]),
        Some(tell(OLD, true))
    );
    assert_eq!(
        told_after(&back, Phase::RolledBack, NEW, &[]),
        Some(tell(OLD, false)),
        "a press for a different version changes nothing"
    );
}
