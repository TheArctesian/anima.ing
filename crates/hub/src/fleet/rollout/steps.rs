//! The order of a rollout (ROL-023, ROL-025). The hub program is not part of a rollout (R-139), but
//! the daemon on the computer of the hub is, always in the last step (R-908 item 2).

use super::{
    membership::place,
    model::{Machine, Reach, Release},
};
use crate::{fleet::builds::Version, ids::DeviceId};

/// A quarter of the machines, and at least one (ROL-023).
#[must_use]
pub const fn step_size(machines: usize) -> usize {
    let quarter = machines / 4;
    if quarter == 0 { 1 } else { quarter }
}

/// `None` when no included machine qualifies; the operator then selects one (ROL-025).
#[must_use]
pub fn first_machine(included: &[Machine]) -> Option<DeviceId> {
    included
        .iter()
        .find(|machine| {
            machine.reach == Reach::Connected
                && !machine.with_hub
                && machine.said.is_some_and(|said| !said.busy)
        })
        .map(|machine| machine.device)
}

/// `first` alone, then `others` in steps (ROL-023); a repeat of `first` in `others` is left out.
#[must_use]
pub fn steps(first: DeviceId, others: &[DeviceId]) -> Vec<Vec<DeviceId>> {
    let rest: Vec<DeviceId> = others
        .iter()
        .copied()
        .filter(|other| *other != first)
        .collect();
    let size = step_size(rest.len() + 1);
    let mut all = vec![vec![first]];
    all.extend(rest.chunks(size).map(<[DeviceId]>::to_vec));
    all
}

/// The steps of a new rollout of `version`: each machine that `place` includes, the first one
/// alone, and the computer of the hub alone in the last step (R-908 item 2). `first` is the choice
/// of the operator, which must be included and must not be the computer of the hub unless no other
/// machine is; `None` lets the hub choose (ROL-025). `None` when no first machine is included or
/// qualifies.
#[must_use]
pub fn planned_steps(
    machines: &[Machine],
    version: Version,
    held: &[Release],
    first: Option<DeviceId>,
) -> Option<Vec<Vec<DeviceId>>> {
    let (hubs, included): (Vec<Machine>, Vec<Machine>) = machines
        .iter()
        .filter(|machine| place(machine, version, held).is_ok())
        .copied()
        .partition(|machine| machine.with_hub);
    let hubs: Vec<DeviceId> = hubs.iter().map(|machine| machine.device).collect();
    if included.is_empty() {
        let alone = *hubs.first()?;
        return first
            .is_none_or(|chosen| chosen == alone)
            .then(|| vec![hubs]);
    }
    let first = match first {
        Some(chosen) => included
            .iter()
            .any(|machine| machine.device == chosen)
            .then_some(chosen)?,
        None => first_machine(&included)?,
    };
    let others: Vec<DeviceId> = included.iter().map(|machine| machine.device).collect();
    let mut all = steps(first, &others);
    if !hubs.is_empty() {
        all.push(hubs);
    }
    Some(all)
}

/// Why a press of `version` with a first machine keeps no rollout (ROL-022, ROL-025).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The hub holds no checked release of the version.
    NoRelease,
    /// No machine can take the release now: none is included, or none of them can be first.
    NoMachine,
    /// The chosen first machine is not included, or it is the computer of the hub while another
    /// machine is; the hub could choose one (R-908 item 2).
    FirstMachine,
}

/// The steps that a press of `version` with `first` keeps: `startRollout` and the read of the
/// planned steps both take them from here, so the two agree (OD-W72).
///
/// # Errors
///
/// The [`Refusal`] of the press.
pub fn press(
    machines: &[Machine],
    version: Version,
    held: &[Release],
    first: Option<DeviceId>,
) -> Result<Vec<Vec<DeviceId>>, Refusal> {
    if !held.iter().any(|release| release.version == version) {
        return Err(Refusal::NoRelease);
    }
    if let Some(all) = planned_steps(machines, version, held, first) {
        return Ok(all);
    }
    let hub_chooses = first.is_some() && planned_steps(machines, version, held, None).is_some();
    Err(if hub_chooses {
        Refusal::FirstMachine
    } else {
        Refusal::NoMachine
    })
}
