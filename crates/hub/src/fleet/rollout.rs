//! The rules of a release rollout (ROL-023 to ROL-028, ROL-039 to ROL-041; K8 Section 8), the
//! releases that it gives (`release`) and the ledger rows that the way back of a hub keeps
//! (`ledger`, ROL-070). The rules read no clock, no database and no network (CQ-021); only
//! `release` reads the release host and its own folder.

mod aim;
pub mod graphql;
mod instruction;
pub mod ledger;
mod membership;
mod model;
mod path;
mod progress;
pub mod push;
pub mod release;
pub mod running;
mod said;
mod state;
mod steps;
pub mod store;
#[cfg(test)]
mod tests;
mod window;

use crate::fleet::{checks, devices, events};

/// A rollout could not be read or kept.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The message stays generic: the source error may hold SQL text (API-010).
    #[error("the rollout store is unavailable")]
    Database(#[from] sqlx::Error),
    #[error("the event log cannot be written")]
    Events(#[from] events::Error),
    /// The update check of a machine could not be kept or reported (R-908 item 1).
    #[error("the update check cannot be kept")]
    Checks(#[source] checks::Error),
    /// The computer of the hub could not be read (R-908 item 2).
    #[error("the devices cannot be read")]
    Devices(#[source] devices::Error),
}

impl Error {
    /// A fixed word for the process log, never the source text (LOG-007).
    #[must_use]
    pub fn fault(&self) -> &'static str {
        match self {
            Self::Database(_) => "database",
            Self::Events(error) => error.fault(),
            Self::Checks(error) => error.fault(),
            Self::Devices(_) => "devices",
        }
    }
}

pub use aim::{AGAIN_FOR, Again, Aiming, Phase, Planned, again_spent, aiming, try_text};
pub use instruction::{Aim, Instruction, instruction};
pub use membership::{LeftOut, left_out, place};
pub use model::{Cause, Machine, Outcome, Reach, Release, Said, Target, Try};
pub use path::next_hop;
pub use progress::{Next, Pace, Rollout, Standing, Step, next, standing};
pub use said::{said, target_named};
pub use state::{Aimed, State, state};
pub use steps::{Refusal, first_machine, planned_steps, press, step_size, steps};
/// What a push keeps of a batch, the machine that the update routes read, and the "Try again" that
/// a request of the record spends (K8 Sections 8.1, 8.3; ROL-032).
pub use store::{Arrival, machine as recorded_machine, spend_again};
pub use window::{Automatically, Window, may_start};
