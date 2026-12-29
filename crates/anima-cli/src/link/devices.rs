//! `anima link devices`: the devices the link permits (LNK-004), with their bytes (LNK-019).

use super::documents::{LinkDevices, link_devices};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;

#[derive(Debug, clap::Args)]
pub struct DevicesArgs;

impl DevicesArgs {
    /// Prints the devices as a table or, with `--json`, as the K1 `LinkDevice` list.
    ///
    /// # Errors
    /// [`Failure`] for a hub refusal (`UNAVAILABLE` when the hub has no link).
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let answer = hub.run::<LinkDevices>(link_devices::Variables).await?;
        invocation.output.data(&answer.link_devices, table)
    }
}

fn table(devices: &Vec<link_devices::LinkDevicesLinkDevices>) -> Table {
    let mut table = Table::new(vec![
        "NAME",
        "FINGERPRINT",
        "ADDRESS",
        "PATH",
        "EXPIRES",
        "STREAMS",
        "SENT",
        "RECEIVED",
        "KEY",
    ]);
    for device in devices {
        let path = match &device.relay {
            Some(relay) => format!("{} ({relay})", enum_name(&device.path)),
            None => enum_name(&device.path),
        };
        table.row(vec![
            device.name.clone().into(),
            device.fingerprint.clone().into(),
            device.address.clone().into(),
            path.into(),
            device.expires_at.clone().unwrap_or_default().into(),
            device.streams.to_string().into(),
            device.sent_bytes.map_or_default(bytes).into(),
            device.received_bytes.map_or_default(bytes).into(),
            device.key.clone().into(),
        ]);
    }
    table
}

/// A count of bytes in binary units with one decimal, for a table: `512 B`, `1.5 KiB`, `3.2 GiB`.
fn bytes(count: f64) -> String {
    const UNITS: [&str; 6] = ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
    if count < 1024.0 {
        return format!("{count:.0} B");
    }
    let mut value = count / 1024.0;
    let mut unit = UNITS[0];
    for next in &UNITS[1..] {
        if value < 1024.0 {
            break;
        }
        value /= 1024.0;
        unit = next;
    }
    format!("{value:.1} {unit}")
}
