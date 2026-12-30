//! The metrics source stays DAEMON, shown as stale, until the operator changes it (R-092 D-7).

use super::documents::{DaemonRevoke, daemon_revoke};
use crate::devices::get::resolve;
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::text::enum_name;
use crate::output::{Phrase, Table};

#[derive(Debug, clap::Args)]
pub struct RevokeArgs {
    /// The device's ID or its exact name.
    device: String,
}

impl RevokeArgs {
    /// Asks for confirmation (`--yes` skips it), revokes and prints the device's metrics source.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown device; [`Failure::Usage`] when it cannot ask; the
    /// hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let device_id = resolve(&hub, &self.device).await?;
        let question = Phrase::from("Revoke the daemon token of ")
            .strong(&self.device)
            .plain("?");
        invocation.prompter.confirm(question)?;
        let device = hub
            .run::<DaemonRevoke>(daemon_revoke::Variables { device_id })
            .await?
            .revoke_daemon_token;
        invocation.output.data(&device, |device| {
            let mut table = Table::record();
            table.pair("Device", device.name.as_str());
            table.pair("Metrics source", enum_name(&device.metrics_source));
            table.pair("Stale", if device.metrics_stale { "yes" } else { "no" });
            table
        })
    }
}
