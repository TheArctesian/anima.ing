use super::{NEW, OLD, device, machine, release, version, with_said};
use crate::fleet::rollout::{
    Reach, Refusal, first_machine, planned_steps, press, step_size, steps,
};

#[test]
fn rol_023_a_step_has_at_most_a_quarter_of_the_machines_and_at_least_one() {
    let sizes: Vec<usize> = [1, 2, 3, 4, 7, 8, 9, 40]
        .into_iter()
        .map(step_size)
        .collect();
    assert_eq!(sizes, [1, 1, 1, 1, 1, 2, 2, 10]);
}

#[test]
fn rol_023_one_machine_is_first_and_alone_then_the_others_in_their_order() {
    let others: Vec<_> = (2..=10).map(device).collect();
    let all = steps(device(1), &others);
    let sizes: Vec<usize> = all.iter().map(Vec::len).collect();
    assert_eq!(sizes, [1, 2, 2, 2, 2, 1]);
    assert_eq!(all.concat(), (1..=10).map(device).collect::<Vec<_>>());
}

#[test]
fn rol_023_a_rollout_of_one_machine_is_one_step() {
    assert_eq!(steps(device(1), &[]), [[device(1)]]);
}

#[test]
fn rol_025_the_operator_can_select_a_different_first_machine_and_it_is_in_one_step_only() {
    let all = steps(device(3), &[device(1), device(2), device(3)]);
    assert_eq!(all, [vec![device(3)], vec![device(1)], vec![device(2)]]);
}

#[test]
fn rol_025_the_policy_takes_the_first_machine_that_is_connected_not_with_the_hub_and_runs_no_job() {
    let mut with_hub = machine(1);
    with_hub.with_hub = true;
    let mut away = machine(2);
    away.reach = Reach::NotConnected;
    let busy = with_said(machine(3), |said| said.busy = true);
    assert_eq!(
        first_machine(&[with_hub, away, busy, machine(4), machine(5)]),
        Some(device(4))
    );
}

#[test]
fn rol_025_the_policy_selects_none_when_no_machine_is_free_and_connected() {
    let mut with_hub = machine(1);
    with_hub.with_hub = true;
    assert_eq!(
        first_machine(&[with_hub, with_said(machine(2), |said| said.busy = true)]),
        None
    );
    assert_eq!(first_machine(&[]), None);
}

#[test]
fn r_908_the_daemon_on_the_computer_of_the_hub_goes_alone_in_the_last_step() {
    let hub = machine(1).on_hubs(&[device(1)]);
    let machines = [hub, machine(2), machine(3), machine(4)];
    let held = [release(NEW, OLD)];
    let all = planned_steps(&machines, version(NEW), &held, None).unwrap();
    assert_eq!(all.last(), Some(&vec![device(1)]));
    assert_eq!(
        all.concat().iter().filter(|one| **one == device(1)).count(),
        1
    );
    assert_eq!(all.first(), Some(&vec![device(2)]));
}

#[test]
fn r_908_the_computer_of_the_hub_is_never_the_first_machine_while_another_is_included() {
    let machines = [machine(1).on_hubs(&[device(1)]), machine(2)];
    let held = [release(NEW, OLD)];
    assert_eq!(
        planned_steps(&machines, version(NEW), &held, Some(device(1))),
        None
    );
}

#[test]
fn r_908_a_rollout_of_the_computer_of_the_hub_alone_is_one_step() {
    let machines = [machine(1).on_hubs(&[device(1)])];
    let held = [release(NEW, OLD)];
    let alone = Some(vec![vec![device(1)]]);
    assert_eq!(planned_steps(&machines, version(NEW), &held, None), alone);
    assert_eq!(
        planned_steps(&machines, version(NEW), &held, Some(device(1))),
        alone
    );
    assert_eq!(
        planned_steps(&machines, version(NEW), &held, Some(device(2))),
        None
    );
}

#[test]
fn od_w72_a_press_keeps_the_steps_of_planned_steps_for_the_hub_choice_and_for_a_chosen_machine() {
    let machines = [
        machine(1).on_hubs(&[device(1)]),
        machine(2),
        machine(3),
        machine(4),
    ];
    let held = [release(NEW, OLD)];
    for first in [None, Some(device(3))] {
        assert_eq!(
            press(&machines, version(NEW), &held, first).ok(),
            planned_steps(&machines, version(NEW), &held, first),
            "{first:?}"
        );
    }
    assert_eq!(
        press(&machines, version(NEW), &held, Some(device(3))),
        Ok(vec![
            vec![device(3)],
            vec![device(2)],
            vec![device(4)],
            vec![device(1)]
        ])
    );
}

#[test]
fn od_w72_a_press_of_a_version_that_the_hub_does_not_hold_is_refused_before_the_machines() {
    let held = [release(NEW, OLD)];
    assert_eq!(
        press(&[machine(1)], version("0.4.0"), &held, None),
        Err(Refusal::NoRelease)
    );
    assert_eq!(
        press(&[], version("0.4.0"), &[], Some(device(1))),
        Err(Refusal::NoRelease)
    );
}

#[test]
fn od_w72_a_chosen_first_machine_that_cannot_be_first_is_told_apart_from_no_machine() {
    let held = [release(NEW, OLD)];
    let mut kept = machine(2);
    kept.held = true;
    let machines = [machine(1).on_hubs(&[device(1)]), kept, machine(3)];
    for chosen in [device(1), device(2), device(9)] {
        assert_eq!(
            press(&machines, version(NEW), &held, Some(chosen)),
            Err(Refusal::FirstMachine),
            "{chosen}"
        );
    }
    let busy = with_said(machine(3), |said| said.busy = true);
    assert_eq!(
        press(&[busy], version(NEW), &held, None),
        Err(Refusal::NoMachine),
        "no machine can be first"
    );
    assert_eq!(
        press(&[kept], version(NEW), &held, Some(device(2))),
        Err(Refusal::NoMachine),
        "the hub cannot choose one either"
    );
}
