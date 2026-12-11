//! The installs of one device that run, and the step lines of one apply (HSE-025, R-NEW-h58k1).
use crate::{
    devices::get::resolve, failure::Failure, hub::Hub, invocation::Invocation, output::Table,
};

use super::super::documents::{
    ApplicationApplies, ApplicationApplyLog, application_applies, application_apply_log,
};

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// List running and recent Compose applies of one device.
    Applies(Applies),
    /// Show the step lines of a managed Compose apply (needs a login).
    ApplyLog(Log),
}

impl Command {
    pub(super) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Applies(args) => args.run(invocation).await,
            Self::ApplyLog(args) => args.run(invocation).await,
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct Applies {
    /// An enrolled device's ID or exact name.
    device: String,
}

#[derive(Debug, clap::Args)]
pub struct Log {
    /// Apply ID printed when the apply was queued.
    id: String,
}

impl Applies {
    /// Print the applies of the device that run, or that ended in the last 15 minutes.
    ///
    /// # Errors
    /// An unknown device or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let applies = list(&hub, &self.device).await?;
        invocation.output.data(&applies, |list| {
            let mut table = Table::new(vec!["APPLY", "APPLICATION", "STATE", "REASON"]);
            for apply in list {
                table.row(vec![
                    apply.id.as_str().into(),
                    apply.application_id.as_str().into(),
                    apply.state.as_str().into(),
                    apply.reason.as_deref().unwrap_or("").into(),
                ]);
            }
            table
        })
    }
}

impl Log {
    /// Print the step lines of the apply. A login only: the hub refuses an API key (D-23).
    ///
    /// # Errors
    /// Missing apply or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let answer = invocation
            .hub()?
            .run::<ApplicationApplyLog>(application_apply_log::Variables { id: self.id })
            .await?
            .application_apply
            .ok_or_else(|| Failure::NotFound {
                message: "No Compose apply has that ID.".to_owned(),
                hint: None,
            })?;
        invocation.output.data(&answer, |value| {
            let mut table = Table::record();
            table.pair("Apply ID", value.id.as_str());
            table.pair("Log", value.log.as_str());
            table
        })
    }
}

/// The applies of one device that run, or that ended in the last 15 minutes.
///
/// # Errors
/// An unknown device or a refusal from the hub.
pub async fn list(
    hub: &Hub,
    device: &str,
) -> Result<Vec<application_applies::ApplicationAppliesApplicationApplies>, Failure> {
    let device_id = resolve(hub, device).await?;
    Ok(hub
        .run::<ApplicationApplies>(application_applies::Variables { device_id })
        .await?
        .application_applies)
}
