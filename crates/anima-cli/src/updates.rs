//! `anima update`: the daemon updates of this hub, its rollouts and the setting "Update
//! automatically" (R-900 item 3; ROL-022 to ROL-052). Each change refuses an API key at the hub
//! (OD-ROL-9) and has no MCP tool; `status` has the MCP read `anima_update_status`, and `plan` the
//! MCP read `anima_update_plan` (OD-W72).

pub mod documents;
pub mod machines;
pub mod plan;
pub mod rollouts;
pub mod setting;
pub mod status;

use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Subcommand)]
pub enum UpdateCommand {
    /// Show the releases that the hub holds, the versions in use, the rollout and the setting; or
    /// the update of one device.
    Status(status::StatusArgs),
    /// Show the steps that `start` would keep now for a release, and the machines left out.
    Plan(plan::PlanArgs),
    /// Start a rollout of a release that the hub holds (login token only).
    Start(rollouts::StartArgs),
    /// Pause a rollout: no new step starts (login token only).
    Pause(rollouts::RolloutArgs),
    /// Continue a paused rollout, also past the machine that stopped it (login token only).
    Continue(rollouts::RolloutArgs),
    /// Stop a rollout: the machines that did not update get nothing more of it (login token only).
    Stop(rollouts::RolloutArgs),
    /// Roll back each machine that a rollout updated to its previous version (login token only).
    Rollback(rollouts::RolloutArgs),
    /// Hold a machine out of each rollout, or let it in again with --off (login token only).
    Hold(machines::HoldArgs),
    /// Let a machine try again the version that it rolled back or refused (login token only).
    TryAgain(machines::TryAgainArgs),
    /// Set "Update automatically" and its window (login token only).
    Set(setting::SetArgs),
}

impl UpdateCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for a refusal of the hub, an unknown device or rollout, or a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Status(args) => args.run(invocation).await,
            Self::Plan(args) => args.run(invocation).await,
            Self::Start(args) => args.run(invocation).await,
            Self::Pause(args) => args.run(invocation, rollouts::Change::Pause).await,
            Self::Continue(args) => args.run(invocation, rollouts::Change::Continue).await,
            Self::Stop(args) => args.run(invocation, rollouts::Change::Stop).await,
            Self::Rollback(args) => args.run(invocation, rollouts::Change::RollBack).await,
            Self::Hold(args) => args.run(invocation).await,
            Self::TryAgain(args) => args.run(invocation).await,
            Self::Set(args) => args.run(invocation).await,
        }
    }
}
