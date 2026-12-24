//! `anima update hold` and `anima update try-again` (ROL-028, ROL-032).

use super::documents::{
    DeviceUpdateHold, DeviceUpdateTryAgain, device_update_hold, device_update_try_again,
};
use super::status::state_words;
use crate::devices::get::resolve;
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::text::enum_name;
use crate::output::{Cell, Table};

#[derive(Debug, clap::Args)]
pub struct HoldArgs {
    /// The device's ID or its exact name.
    device: String,
    /// Let the machine take part in the rollouts again.
    #[arg(long)]
    off: bool,
}

#[derive(Debug, clap::Args)]
pub struct TryAgainArgs {
    /// The device's ID or its exact name.
    device: String,
}

fn table(state: &str, told: Option<&str>, held: bool) -> Table {
    let (words, tone) = state_words(state);
    let mut table = Table::record();
    table.pair("Update", Cell::toned(words, tone));
    table.pair("Told", told.unwrap_or("-"));
    table.pair("Held", if held { "yes" } else { "no" });
    table
}

impl HoldArgs {
    /// Holds or releases the machine and prints its update.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown device; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let device_id = resolve(&hub, &self.device).await?;
        let variables = device_update_hold::Variables {
            device_id,
            held: !self.off,
        };
        let update = hub
            .run::<DeviceUpdateHold>(variables)
            .await?
            .hold_device_update;
        invocation.output.data(&update, |update| {
            table(
                &enum_name(&update.state),
                update.told.as_deref(),
                update.held,
            )
        })
    }
}

impl TryAgainArgs {
    /// Opens a "Try again" and prints the machine's update.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown device; `CONFLICT` when it has no try to repeat.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let device_id = resolve(&hub, &self.device).await?;
        let variables = device_update_try_again::Variables { device_id };
        let update = hub
            .run::<DeviceUpdateTryAgain>(variables)
            .await?
            .try_device_update_again;
        invocation.output.data(&update, |update| {
            table(
                &enum_name(&update.state),
                update.told.as_deref(),
                update.held,
            )
        })
    }
}
