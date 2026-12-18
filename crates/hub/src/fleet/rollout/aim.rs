//! What the rollouts of the hub ask of one machine (ROL-027, ROL-031, ROL-040; K8 Section 8.2), and
//! when a "Try again" of the operator is spent (ROL-032).

use chrono::{DateTime, TimeDelta, Utc};

use super::{
    instruction::Aim,
    model::{Outcome, Try},
    progress::Step,
};
use crate::{fleet::builds::Version, ids::DeviceId};

/// Where a rollout is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Running,
    /// No new step starts; the started steps go on.
    Paused,
    /// No new step starts, and a machine that did not update gets nothing more of it (ROL-027).
    Stopped,
    /// Each machine that has its version goes back to its previous one (ROL-027, ROL-031).
    RolledBack,
    Finished,
}

/// A rollout as the aim reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planned {
    pub version: Version,
    pub phase: Phase,
    pub steps: Vec<Step>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Aiming {
    pub aim: Option<Aim>,
    /// A rollout includes the machine and its step did not start (K8 Section 8.4).
    pub waits_for_step: bool,
}

/// The aim of the newest rollout of `planned` (newest first) that includes `device` and still asks
/// it something. `again` is the version of an open "Try again" (ROL-032).
#[must_use]
pub fn aiming(
    device: DeviceId,
    installed: Option<Version>,
    again: Option<Version>,
    planned: &[Planned],
) -> Aiming {
    for rollout in planned {
        let Some(step) = rollout
            .steps
            .iter()
            .find(|step| step.machines.contains(&device))
        else {
            continue;
        };
        let started = step.started_at.is_some();
        let has_it = installed == Some(rollout.version);
        match rollout.phase {
            Phase::RolledBack if has_it => {
                return Aiming {
                    aim: Some(Aim::Back),
                    waits_for_step: false,
                };
            }
            Phase::RolledBack => return Aiming::default(),
            Phase::Stopped if started && has_it => return Aiming::default(),
            Phase::Stopped => {}
            Phase::Finished if !started => {}
            Phase::Running | Phase::Paused | Phase::Finished => {
                let aim = started.then_some(Aim::Forward {
                    version: rollout.version,
                    again: again == Some(rollout.version),
                });
                return Aiming {
                    aim,
                    waits_for_step: !started,
                };
            }
        }
    }
    Aiming::default()
}

/// How long the hub sends `again` at most after the first answer that carried it, for a machine
/// whose report cannot show a new try (a refusal looks the same each time).
pub const AGAIN_FOR: TimeDelta = TimeDelta::hours(1);

/// The newest try of a machine as one text, to see when it changed after a "Try again".
#[must_use]
pub fn try_text(last: Option<Try>) -> String {
    last.map_or_else(
        || "none".to_owned(),
        |tried| {
            let outcome = match tried.outcome {
                Outcome::Installed => "installed".to_owned(),
                Outcome::RolledBack(cause) => format!("rolled_back {cause:?}"),
                Outcome::Refused(cause) => format!("refused {cause:?}"),
            };
            format!("{} {outcome} {}", tried.version, tried.tries)
        },
    )
}

/// The "Try again" of `version`, pressed when the newest try of the machine was `from`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Again {
    pub version: Version,
    pub from: String,
    /// When an answer first carried `again`; `None` before that.
    pub sent_at: Option<DateTime<Utc>>,
}

/// True when the machine acted on the "Try again": it has the version, or it reported a newer try
/// after an answer carried `again`, or [`AGAIN_FOR`] passed since then.
#[must_use]
pub fn again_spent(
    again: &Again,
    installed: Option<Version>,
    last: Option<Try>,
    now: DateTime<Utc>,
) -> bool {
    let Some(sent_at) = again.sent_at else {
        return installed == Some(again.version);
    };
    installed == Some(again.version)
        || now - sent_at >= AGAIN_FOR
        || (try_text(last) != again.from
            && last.is_some_and(|tried| tried.version == again.version))
}
