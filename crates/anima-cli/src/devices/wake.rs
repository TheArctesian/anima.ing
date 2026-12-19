use super::documents::{DeviceWake, device_wake};
use super::get::resolve;
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;

#[derive(Debug, clap::Args)]
pub struct WakeArgs {
    /// The device's ID or its exact name.
    device: String,
}

impl WakeArgs {
    /// Prints when the packet was sent, which device sent it and which way: a device of the
    /// link on the same network, or the wake relay of the site (TRL-004).
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown device; the hub's refusal, such as a site with
    /// no wake relay.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let device_id = resolve(&hub, &self.device).await?;
        let sent = hub
            .run::<DeviceWake>(device_wake::Variables { device_id })
            .await?
            .wake_device;
        invocation.output.data(&sent, |sent| {
            let mut table = Table::record();
            table.pair("Sent at", sent.sent_at.as_str());
            table.pair("Sent by", sent.relay_name.as_str());
            table.pair("Through", route_words(&enum_name(&sent.route)));
            table
        })
    }
}

/// The words of a `WakeRoute`; a route that this command does not know is shown as it is.
pub(crate) fn route_words(route: &str) -> String {
    match route {
        "LINK_DEVICE" => "a device of the link on the same network".to_owned(),
        "SITE_RELAY" => "the wake relay of the site".to_owned(),
        other => other.to_lowercase(),
    }
}
