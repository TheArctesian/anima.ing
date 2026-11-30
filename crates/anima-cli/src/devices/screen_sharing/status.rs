use super::Setup;
use super::documents::{ScreenSharingStatus, screen_sharing_status};
use crate::devices::get::resolve;
use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;

#[derive(Debug, clap::Args)]
pub struct StatusArgs {
    /// The device's ID or its exact name.
    device: String,
}

impl StatusArgs {
    /// Prints the last setup and the VNC settings or, with `--json`, the device's `id`, `name`,
    /// `screenSharingSetup` and `vnc`.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown device; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let id = resolve(&hub, &self.device).await?;
        let device = device(&hub, &id).await?;
        invocation.output.data(&device, table)
    }
}

/// The device's last setup; `None` when nobody asked for one.
///
/// # Errors
/// As [`StatusArgs::run`].
pub async fn setup_of(hub: &Hub, id: &str) -> Result<Option<Setup>, Failure> {
    let device = device(hub, id).await?;
    Ok(device.screen_sharing_setup.as_ref().map(Setup::from))
}

async fn device(
    hub: &Hub,
    id: &str,
) -> Result<screen_sharing_status::ScreenSharingStatusDevice, Failure> {
    let variables = screen_sharing_status::Variables { id: id.to_owned() };
    hub.run::<ScreenSharingStatus>(variables)
        .await?
        .device
        .ok_or_else(|| Failure::NotFound {
            message: format!("No device has the ID {id}."),
            hint: Some(Hint::run("anima device list")),
        })
}

fn table(device: &screen_sharing_status::ScreenSharingStatusDevice) -> Table {
    let mut table = Table::record();
    table.pair("Name", device.name.as_str());
    table.pair("ID", device.id.as_str());
    match &device.screen_sharing_setup {
        Some(setup) => Setup::from(setup).rows(&mut table),
        None => table.pair("Setup", "never asked"),
    }
    let vnc = &device.vnc;
    table.pair("VNC", if vnc.enabled { "on" } else { "off" });
    table.pair("VNC port", vnc.port.to_string());
    if let Some(username) = &vnc.username {
        table.pair("VNC user name", username.as_str());
    }
    let credential = match (vnc.credential_stored, &vnc.credential_source) {
        (false, _) => "none".to_owned(),
        (true, Some(source)) => format!("stored, set by {}", enum_name(source)),
        (true, None) => "stored".to_owned(),
    };
    table.pair("VNC credential", credential);
    table
}
