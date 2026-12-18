//! What a rollout does next (ROL-026, ROL-027, ROL-039).

use chrono::{DateTime, TimeDelta, Utc};

use super::{
    model::{Cause, Machine, Outcome, Reach, Release},
    path::next_hop,
};
use crate::{fleet::builds::Version, ids::DeviceId};

/// The waits of a rollout (ROL-026, ROL-047; OD-ROL-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    /// From the good first machine to the start of the next step.
    pub after_first: TimeDelta,
    /// From each other good step to the start of the next one.
    pub between: TimeDelta,
}

impl Pace {
    /// A rollout that the operator started with the press.
    pub const PRESSED: Self = Self {
        after_first: TimeDelta::minutes(10),
        between: TimeDelta::minutes(10),
    };
    /// A rollout that the hub started by itself (ROL-047).
    pub const AUTOMATIC: Self = Self {
        after_first: TimeDelta::hours(1),
        between: TimeDelta::minutes(10),
    };
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub machines: Vec<DeviceId>,
    pub started_at: Option<DateTime<Utc>>,
    /// When each machine of the step had passed its check or had left the step.
    pub good_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rollout {
    pub version: Version,
    pub steps: Vec<Step>,
    pub pace: Pace,
    /// The machines whose rollback or refusal the operator saw and continued after (ROL-027).
    pub continued_after: Vec<DeviceId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// It passed its check (ROL-029), or it has a higher version.
    Passed,
    /// Not connected (ROL-039), or the hub tells it nothing (held, switch off, no update
    /// function, token ended).
    Left,
    /// It updates, it checks, or it is busy and did not start (ROL-028).
    Pending,
    /// It rolled back or refused the release, or a release between (ROL-027, ROL-041).
    Failed,
}

/// The outcome of a try comes before the connection, as in the states of K8 Section 8.4. `held` is
/// each release that the hub holds, to find the release between that it tells now (ROL-041).
#[must_use]
pub fn standing(machine: &Machine, version: Version, held: &[Release]) -> Standing {
    let Some(said) = machine.said.filter(|said| said.switch_on) else {
        return Standing::Left;
    };
    if machine.held || machine.reach == Reach::TokenEnded {
        return Standing::Left;
    }
    if machine
        .installed
        .is_some_and(|installed| installed > version)
    {
        return Standing::Passed;
    }
    // The release between that the hub tells the machine now (ROL-041) fails the step as
    // `version` does. The newest try stays until the next one ends, so a try of a different
    // release is an old one and fails nothing.
    let between = machine
        .installed
        .zip(said.target)
        .and_then(|(installed, target)| next_hop(installed, target, version, held))
        .filter(|hop| *hop < version);
    let failed_between = said.last.is_some_and(|tried| {
        Some(tried.version) == between
            && !matches!(
                tried.outcome,
                Outcome::Installed | Outcome::RolledBack(Cause::Asked)
            )
    });
    if failed_between {
        return Standing::Failed;
    }
    match said
        .last
        .filter(|tried| tried.version == version)
        .map(|tried| tried.outcome)
    {
        // A rollback that the hub asked for names the version that it left, and failed nothing.
        Some(Outcome::RolledBack(Cause::Asked)) => Standing::Left,
        Some(Outcome::Refused(_) | Outcome::RolledBack(_)) => Standing::Failed,
        Some(Outcome::Installed) if machine.installed == Some(version) => Standing::Passed,
        _ if machine.reach != Reach::Connected => Standing::Left,
        _ => Standing::Pending,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    Start(usize),
    /// The step is good now; its wait starts.
    Good(usize),
    /// No new step starts until the operator continues (ROL-027).
    Stop(DeviceId),
    /// A machine that left its step updates alone when it connects (ROL-040).
    Finish,
    Wait,
}

/// A machine that is not in `machines` left its step; `held` is each release that the hub holds.
#[must_use]
pub fn next(rollout: &Rollout, machines: &[Machine], held: &[Release], now: DateTime<Utc>) -> Next {
    let standing_of = |device: &DeviceId| {
        machines
            .iter()
            .find(|machine| machine.device == *device)
            .map_or(Standing::Left, |machine| {
                standing(machine, rollout.version, held)
            })
    };
    let started = rollout
        .steps
        .iter()
        .take_while(|step| step.started_at.is_some());
    let failed = started
        .clone()
        .flat_map(|step| &step.machines)
        .find(|device| {
            standing_of(device) == Standing::Failed && !rollout.continued_after.contains(device)
        });
    if let Some(device) = failed {
        return Next::Stop(*device);
    }
    let Some(index) = started.count().checked_sub(1) else {
        return if rollout.steps.is_empty() {
            Next::Finish
        } else {
            Next::Start(0)
        };
    };
    let step = &rollout.steps[index];
    let Some(good_at) = step.good_at else {
        let waits = step
            .machines
            .iter()
            .any(|device| standing_of(device) == Standing::Pending);
        // The first step proves the release: it is never good while none of its machines passed
        // its check, also when each of them left it (ROL-026, U11 review F3).
        let proved = index > 0
            || step
                .machines
                .iter()
                .any(|device| standing_of(device) == Standing::Passed);
        return if waits || !proved {
            Next::Wait
        } else {
            Next::Good(index)
        };
    };
    if index + 1 == rollout.steps.len() {
        return Next::Finish;
    }
    let wait = if index == 0 {
        rollout.pace.after_first
    } else {
        rollout.pace.between
    };
    if now >= good_at + wait {
        Next::Start(index + 1)
    } else {
        Next::Wait
    }
}
