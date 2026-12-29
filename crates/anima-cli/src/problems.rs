//! `anima problem`: the problems of the devices (PRB-009).

pub mod brief;
pub(crate) mod collect;
mod documents;
mod facts;

use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Subcommand)]
pub enum ProblemCommand {
    /// What the hub knows about the problems of a device: their start, the last 24 hours, the
    /// devices that depend on it, and the changes of the last 7 days.
    Brief(brief::BriefArgs),
}

impl ProblemCommand {
    /// # Errors
    /// [`Failure`] for an unknown device or a refusal of the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Brief(args) => args.run(invocation).await,
        }
    }
}
