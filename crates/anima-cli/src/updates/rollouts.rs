//! `anima update start`, `pause`, `continue`, `stop` and `rollback` (ROL-022, ROL-025, ROL-027).

use serde::Serialize;

use super::documents::{
    RolloutPause, RolloutRollBack, RolloutStart, RolloutStop, rollout_pause, rollout_roll_back,
    rollout_start, rollout_stop,
};
use crate::devices::get::resolve;
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;

#[derive(Debug, clap::Args)]
pub struct StartArgs {
    /// The version of a release that the hub holds, such as 0.9.0.
    #[arg(value_name = "VERSION")]
    release: String,
    /// The first machine, by ID or exact name, in place of the one that the hub chooses (ROL-025).
    #[arg(long)]
    first: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct RolloutArgs {
    /// The rollout's ID, from `anima update status`.
    id: String,
}

#[derive(Clone, Copy, Debug)]
pub enum Change {
    Pause,
    Continue,
    Stop,
    RollBack,
}

/// What each mutation answers about the rollout.
#[derive(Debug, Serialize)]
struct Answer {
    id: String,
    version: String,
    state: String,
    steps: usize,
    started: usize,
    stopped_for: Option<String>,
}

fn table(answer: &Answer) -> Table {
    let mut table = Table::record();
    table.pair("Rollout", answer.id.as_str());
    table.pair("Version", answer.version.as_str());
    table.pair("State", answer.state.to_lowercase().as_str());
    table.pair(
        "Steps",
        format!("{} of {} started", answer.started, answer.steps).as_str(),
    );
    if let Some(device) = &answer.stopped_for {
        table.pair("Stopped for", device.as_str());
    }
    table
}

macro_rules! answer {
    ($rollout:expr) => {{
        let rollout = $rollout;
        Answer {
            id: rollout.id,
            version: rollout.version,
            state: enum_name(&rollout.state),
            steps: rollout.steps.len(),
            started: rollout
                .steps
                .iter()
                .filter(|step| step.started_at.is_some())
                .count(),
            stopped_for: rollout.stopped_for,
        }
    }};
}

impl StartArgs {
    /// Starts the rollout and prints it.
    ///
    /// # Errors
    /// The hub's refusal: `CONFLICT` while a rollout runs or when no machine can take the release.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let first_device_id = match &self.first {
            Some(first) => Some(resolve(&hub, first).await?),
            None => None,
        };
        let variables = rollout_start::Variables {
            version: self.release,
            first_device_id,
        };
        let rollout = hub.run::<RolloutStart>(variables).await?.start_rollout;
        invocation.output.data(&answer!(rollout), table)
    }
}

impl RolloutArgs {
    /// Makes the change and prints the rollout.
    ///
    /// # Errors
    /// The hub's refusal: `NOT_FOUND` for an unknown rollout, `CONFLICT` for one that has ended.
    pub async fn run(self, invocation: &Invocation, change: Change) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let id = self.id;
        let answer = match change {
            Change::Pause | Change::Continue => {
                let paused = matches!(change, Change::Pause);
                let variables = rollout_pause::Variables { id, paused };
                answer!(hub.run::<RolloutPause>(variables).await?.pause_rollout)
            }
            Change::Stop => {
                let variables = rollout_stop::Variables { id };
                answer!(hub.run::<RolloutStop>(variables).await?.stop_rollout)
            }
            Change::RollBack => {
                let variables = rollout_roll_back::Variables { id };
                answer!(
                    hub.run::<RolloutRollBack>(variables)
                        .await?
                        .roll_back_rollout
                )
            }
        };
        invocation.output.data(&answer, table)
    }
}
