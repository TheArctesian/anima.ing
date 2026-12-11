//! The pick of a machine for a run of a bot or a start of a session on "any device" (THR-291,
//! task TH221). Pure: the facts of each machine are parameters, read by the caller at its edge.
//!
//! The hub and the nodes are equals. Of the machines that can take the run now, the pick is the
//! one with the fewest active runs and threads of Code; a tie goes to the machine whose last run of
//! this bot is the oldest (a machine that never ran it is the oldest of all); a tie after that goes
//! to the hub, then to the node with the lowest device ID, so that the same facts give the same
//! machine.

use std::cmp::Ordering;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::ids::DeviceId;

/// Where a run can go: the runner of the hub, or a node in a folder that it offered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::fleet) enum Machine {
    Hub,
    Node { device: DeviceId, folder: String },
}

impl Machine {
    /// The stable order of the last tie: the hub first, then the nodes by device ID and folder.
    fn order(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Hub, Self::Hub) => Ordering::Equal,
            (Self::Hub, Self::Node { .. }) => Ordering::Less,
            (Self::Node { .. }, Self::Hub) => Ordering::Greater,
            (
                Self::Node { device, folder },
                Self::Node {
                    device: d,
                    folder: f,
                },
            ) => (Uuid::from(*device), folder).cmp(&(Uuid::from(*d), f)),
        }
    }
}

/// One machine and the facts that the pick reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::fleet) struct Candidate {
    pub machine: Machine,
    /// Each gate of the machine passes now: for the hub, the runner is ready with the program and
    /// holds a copy of its sign-in; for a node, it is up, takes work and offers the folder for the
    /// program and the repository, and its account is not Limited.
    pub can_take: bool,
    /// The active runs and threads of Code on the machine.
    pub load: u32,
    /// When this bot last ran on the machine; `None` when it never did, and for a session.
    pub last_run: Option<DateTime<Utc>>,
}

/// The machine for the run, or `None` when no candidate can take it.
#[must_use]
pub(in crate::fleet) fn pick(candidates: &[Candidate]) -> Option<&Machine> {
    candidates
        .iter()
        .filter(|candidate| candidate.can_take)
        .min_by(|a, b| {
            (a.load, a.last_run)
                .cmp(&(b.load, b.last_run))
                .then_with(|| a.machine.order(&b.machine))
        })
        .map(|candidate| &candidate.machine)
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone as _;
    use proptest::prelude::*;

    use super::*;

    fn node(id: u128) -> Machine {
        Machine::Node {
            device: DeviceId::from(Uuid::from_u128(id)),
            folder: "/work/anima".to_owned(),
        }
    }

    fn at(hour: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 10, hour, 0, 0).unwrap()
    }

    fn candidate(machine: Machine, can_take: bool, load: u32, last_run: Option<u32>) -> Candidate {
        Candidate {
            machine,
            can_take,
            load,
            last_run: last_run.map(at),
        }
    }

    #[test]
    fn no_candidate_that_can_take_the_run_picks_nothing() {
        assert_eq!(pick(&[]), None);
        let busy = [
            candidate(Machine::Hub, false, 0, None),
            candidate(node(1), false, 0, None),
        ];
        assert_eq!(pick(&busy), None);
    }

    #[test]
    fn the_fewest_active_runs_and_threads_win() {
        let candidates = [
            candidate(Machine::Hub, true, 2, None),
            candidate(node(1), true, 1, None),
            candidate(node(2), true, 3, None),
        ];
        assert_eq!(pick(&candidates), Some(&node(1)));
    }

    #[test]
    fn a_machine_that_cannot_take_the_run_loses_even_when_idle() {
        let candidates = [
            candidate(Machine::Hub, false, 0, None),
            candidate(node(1), true, 5, None),
        ];
        assert_eq!(pick(&candidates), Some(&node(1)));
    }

    #[test]
    fn a_tie_goes_to_the_oldest_last_run_and_never_ran_is_oldest() {
        let candidates = [
            candidate(Machine::Hub, true, 1, Some(9)),
            candidate(node(1), true, 1, Some(7)),
            candidate(node(2), true, 1, Some(8)),
        ];
        assert_eq!(pick(&candidates), Some(&node(1)));
        let with_new = [candidates[0].clone(), candidate(node(3), true, 1, None)];
        assert_eq!(pick(&with_new), Some(&node(3)));
    }

    #[test]
    fn the_last_tie_goes_to_the_hub_then_the_lowest_device() {
        let nodes = [
            candidate(node(9), true, 0, None),
            candidate(node(4), true, 0, None),
        ];
        assert_eq!(pick(&nodes), Some(&node(4)));
        let with_hub = [
            nodes[0].clone(),
            nodes[1].clone(),
            candidate(Machine::Hub, true, 0, None),
        ];
        assert_eq!(pick(&with_hub), Some(&Machine::Hub));
    }

    fn machines() -> impl Strategy<Value = Machine> {
        prop_oneof![Just(Machine::Hub), (0_u128..6).prop_map(node)]
    }

    fn candidates() -> impl Strategy<Value = Vec<Candidate>> {
        let one = (
            machines(),
            any::<bool>(),
            0_u32..5,
            proptest::option::of(0_u32..24),
        )
            .prop_map(|(machine, can_take, load, last)| candidate(machine, can_take, load, last));
        proptest::collection::vec(one, 0..8)
    }

    proptest! {
        #[test]
        fn the_pick_can_take_the_run_and_has_the_least_load(list in candidates()) {
            let able: Vec<&Candidate> = list.iter().filter(|c| c.can_take).collect();
            match pick(&list) {
                None => prop_assert!(able.is_empty()),
                Some(machine) => {
                    let chosen = able.iter().find(|c| &c.machine == machine);
                    prop_assert!(chosen.is_some(), "the pick is a machine that can take the run");
                    let least = able.iter().map(|c| c.load).min();
                    let chosen_load = able
                        .iter()
                        .filter(|c| &c.machine == machine)
                        .map(|c| c.load)
                        .min();
                    prop_assert_eq!(chosen_load, least);
                }
            }
        }

        #[test]
        fn the_order_of_the_list_does_not_change_the_pick(list in candidates()) {
            let mut reversed = list.clone();
            reversed.reverse();
            prop_assert_eq!(pick(&list), pick(&reversed));
        }
    }
}
