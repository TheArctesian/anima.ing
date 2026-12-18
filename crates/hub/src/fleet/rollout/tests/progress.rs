use chrono::TimeDelta;

use super::{
    NEW, OLD, at, device, machine, release, rolled_back, tried, updated, version, with_said,
};
use crate::fleet::rollout::{
    Cause, Machine, Next, Outcome, Pace, Reach, Release, Rollout, Standing, Step, next, standing,
};

/// A release between the installed version and the version of the rollout (ROL-041).
const MIDDLE: &str = "0.2.9";

fn rollout(started: usize, pace: Pace) -> Rollout {
    let step = |index: usize, machines: &[u8]| Step {
        machines: machines.iter().copied().map(device).collect(),
        started_at: (index < started).then(|| at(0)),
        good_at: None,
    };
    Rollout {
        version: version(NEW),
        steps: vec![step(0, &[1]), step(1, &[2, 3]), step(2, &[4, 5])],
        pace,
        continued_after: Vec::new(),
    }
}

fn fleet() -> Vec<Machine> {
    (1..=5).map(machine).collect()
}

fn good(mut rollout: Rollout, index: usize, seconds: i64) -> Rollout {
    rollout.steps[index].good_at = Some(at(seconds));
    rollout
}

#[test]
fn rol_023_a_new_rollout_starts_with_its_first_step() {
    assert_eq!(
        next(&rollout(0, Pace::PRESSED), &fleet(), &[], at(0)),
        Next::Start(0)
    );
}

#[test]
fn rol_026_a_step_is_good_only_when_each_of_its_machines_passed_its_check() {
    let mut machines = fleet();
    assert_eq!(
        next(&rollout(1, Pace::PRESSED), &machines, &[], at(60)),
        Next::Wait
    );
    machines[0].installed = Some(version(NEW));
    assert_eq!(standing(&machines[0], version(NEW), &[]), Standing::Pending);
    assert_eq!(
        next(&rollout(1, Pace::PRESSED), &machines, &[], at(60)),
        Next::Wait
    );
    machines[0] = updated(machine(1), NEW);
    assert_eq!(
        next(&rollout(1, Pace::PRESSED), &machines, &[], at(60)),
        Next::Good(0)
    );
    machines[1] = updated(machine(2), NEW);
    assert_eq!(
        next(
            &good(rollout(2, Pace::PRESSED), 0, 60),
            &machines,
            &[],
            at(900)
        ),
        Next::Wait
    );
}

#[test]
fn rol_026_the_next_step_starts_10_minutes_after_a_good_step_and_not_earlier() {
    let mut machines = fleet();
    machines[0] = updated(machine(1), NEW);
    let after_first = good(rollout(1, Pace::PRESSED), 0, 60);
    assert_eq!(next(&after_first, &machines, &[], at(60 + 599)), Next::Wait);
    assert_eq!(
        next(&after_first, &machines, &[], at(60 + 600)),
        Next::Start(1)
    );
}

#[test]
fn rol_047_an_automatic_rollout_waits_1_hour_after_the_first_machine_and_10_minutes_after_each_other_step()
 {
    assert_eq!(Pace::AUTOMATIC.after_first, TimeDelta::hours(1));
    let mut machines = fleet();
    for machine in &mut machines[..3] {
        *machine = updated(*machine, NEW);
    }
    let after_first = good(rollout(1, Pace::AUTOMATIC), 0, 0);
    assert_eq!(next(&after_first, &machines, &[], at(3599)), Next::Wait);
    assert_eq!(next(&after_first, &machines, &[], at(3600)), Next::Start(1));
    let after_second = good(good(rollout(2, Pace::AUTOMATIC), 0, 0), 1, 4000);
    assert_eq!(next(&after_second, &machines, &[], at(4599)), Next::Wait);
    assert_eq!(
        next(&after_second, &machines, &[], at(4600)),
        Next::Start(2)
    );
}

#[test]
fn rol_027_a_rollback_or_a_refusal_stops_the_rollout_and_the_operator_can_continue() {
    let mut machines = fleet();
    machines[0] = updated(machine(1), NEW);
    machines[2] = rolled_back(machine(3), NEW, 1);
    let mut stopped = good(rollout(2, Pace::PRESSED), 0, 0);
    assert_eq!(
        next(&stopped, &machines, &[], at(9000)),
        Next::Stop(device(3))
    );
    machines[1] = updated(machine(2), NEW);
    assert_eq!(
        next(&stopped, &machines, &[], at(9000)),
        Next::Stop(device(3))
    );
    stopped.continued_after.push(device(3));
    assert_eq!(next(&stopped, &machines, &[], at(9000)), Next::Good(1));
    machines[2] = tried(machine(3), NEW, Outcome::Refused(Cause::RecordSignature), 1);
    stopped.continued_after.clear();
    assert_eq!(
        next(&stopped, &machines, &[], at(9000)),
        Next::Stop(device(3))
    );
}

#[test]
fn rol_027_a_failure_in_a_step_that_did_not_start_does_not_stop_the_rollout() {
    let mut machines = fleet();
    machines[4] = rolled_back(machine(5), NEW, 2);
    assert_eq!(
        next(&rollout(1, Pace::PRESSED), &machines, &[], at(60)),
        Next::Wait
    );
}

#[test]
fn rol_039_a_step_does_not_wait_for_a_machine_that_is_not_connected() {
    let mut machines = fleet();
    machines[0] = updated(machine(1), NEW);
    machines[1].reach = Reach::NotConnected;
    machines[2] = updated(machine(3), NEW);
    assert_eq!(standing(&machines[1], version(NEW), &[]), Standing::Left);
    assert_eq!(
        next(
            &good(rollout(2, Pace::PRESSED), 0, 0),
            &machines,
            &[],
            at(9000)
        ),
        Next::Good(1)
    );
}

#[test]
fn rol_039_the_rollout_can_finish_without_the_machines_that_are_not_connected() {
    let mut machines = fleet();
    for machine in &mut machines[..3] {
        *machine = updated(*machine, NEW);
    }
    machines[3].reach = Reach::NotConnected;
    machines[4].reach = Reach::NotConnected;
    let last = good(good(rollout(3, Pace::PRESSED), 0, 0), 1, 700);
    assert_eq!(next(&last, &machines, &[], at(2000)), Next::Good(2));
    assert_eq!(
        next(&good(last, 2, 2000), &machines, &[], at(2000)),
        Next::Finish
    );
}

#[test]
fn rol_028_a_later_step_does_not_wait_for_a_machine_that_the_hub_tells_nothing() {
    let leaving = |number: u8| {
        let mut held = machine(number);
        held.held = true;
        let mut gone = machine(number);
        gone.said = None;
        let mut ended = machine(number);
        ended.reach = Reach::TokenEnded;
        let off = with_said(machine(number), |said| said.switch_on = false);
        [held, gone, ended, off]
    };
    // The first step is proved by its machine; a first step with no pass waits (U11 F3, review.rs).
    let first = good(rollout(2, Pace::PRESSED), 0, 0);
    for (left, other) in leaving(2).into_iter().zip(leaving(3)) {
        assert_eq!(standing(&left, version(NEW), &[]), Standing::Left);
        let machines = [updated(machine(1), NEW), left, other];
        assert_eq!(next(&first, &machines, &[], at(60)), Next::Good(1));
    }
}

#[test]
fn rol_028_a_step_waits_for_a_busy_machine_that_is_connected() {
    let busy = with_said(machine(1), |said| said.busy = true);
    assert_eq!(standing(&busy, version(NEW), &[]), Standing::Pending);
    assert_eq!(
        next(&rollout(1, Pace::PRESSED), &[busy], &[], at(86_400)),
        Next::Wait
    );
}

#[test]
fn rol_040_a_machine_with_a_higher_version_passed_and_a_rollback_comes_before_the_connection() {
    let mut newer = machine(1);
    newer.installed = Some(version("0.3.1"));
    assert_eq!(standing(&newer, version(NEW), &[]), Standing::Passed);
    let mut away = rolled_back(machine(2), NEW, 1);
    away.reach = Reach::NotConnected;
    assert_eq!(standing(&away, version(NEW), &[]), Standing::Failed);
}

#[test]
fn a_rollout_with_no_step_is_complete() {
    let mut empty = rollout(0, Pace::PRESSED);
    empty.steps.clear();
    assert_eq!(next(&empty, &[], &[], at(0)), Next::Finish);
}

#[test]
fn rol_027_a_rollback_that_the_hub_asked_for_is_not_a_failed_machine() {
    let asked = tried(machine(1), NEW, Outcome::RolledBack(Cause::Asked), 1);
    assert_eq!(standing(&asked, version(NEW), &[]), Standing::Left);
    let failed = rolled_back(machine(1), NEW, 1);
    assert_eq!(standing(&failed, version(NEW), &[]), Standing::Failed);
}

/// The releases that the hub holds when 0.3.0 cannot replace 0.2.3, so that the hub tells 0.2.9
/// on the way (ROL-041).
fn on_the_way() -> [Release; 2] {
    [release(MIDDLE, "0.1.0"), release(NEW, MIDDLE)]
}

/// U11 final pass H3 (ROL-027, ROL-041): a failed try of the release between that the hub tells
/// stops the rollout.
#[test]
fn rol_027_a_refused_or_rolled_back_release_between_stops_the_rollout() {
    let refused = tried(
        machine(1),
        MIDDLE,
        Outcome::Refused(Cause::NotReplaceable),
        1,
    );
    let rolled = rolled_back(machine(1), MIDDLE, 1);
    for failed in [refused, rolled] {
        assert_eq!(
            next(&rollout(1, Pace::PRESSED), &[failed], &on_the_way(), at(60)),
            Next::Stop(device(1))
        );
    }
    let asked = tried(machine(1), MIDDLE, Outcome::RolledBack(Cause::Asked), 1);
    assert_eq!(
        standing(&asked, version(NEW), &on_the_way()),
        Standing::Pending
    );
}

/// U11 final pass H3 (ROL-027): an old failed try at or below the installed version stops nothing.
#[test]
fn rol_027_an_old_failed_try_at_or_below_the_installed_version_stops_nothing() {
    let mut on_middle = machine(1);
    on_middle.installed = Some(version(MIDDLE));
    let below = rolled_back(on_middle, OLD, 2);
    let at_installed = tried(on_middle, MIDDLE, Outcome::Refused(Cause::FetchFailed), 1);
    for old in [below, at_installed] {
        assert_eq!(
            standing(&old, version(NEW), &on_the_way()),
            Standing::Pending
        );
        assert_eq!(
            next(&rollout(1, Pace::PRESSED), &[old], &on_the_way(), at(60)),
            Next::Wait
        );
    }
}

/// U11 final pass, review of H3 (ROL-027): the newest try of a machine stays until its next try
/// ends. A machine rolled back 0.2.9 in a rollout that the operator stopped; the hub now holds a
/// 0.3.0 that can replace 0.2.3, so a rollout of 0.3.0 tells it 0.3.0, and the old rollback of
/// 0.2.9 is no failure of that rollout.
#[test]
fn rol_027_an_old_failed_try_of_a_release_that_the_hub_no_longer_tells_stops_nothing() {
    let held = [release(MIDDLE, "0.1.0"), release(NEW, "0.1.0")];
    let earlier = rolled_back(machine(1), MIDDLE, 1);
    assert_eq!(standing(&earlier, version(NEW), &held), Standing::Pending);
    assert_eq!(
        next(&rollout(1, Pace::PRESSED), &[earlier], &held, at(60)),
        Next::Wait
    );
}
