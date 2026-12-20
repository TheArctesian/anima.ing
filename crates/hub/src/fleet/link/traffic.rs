//! What the link counts of each device: its path and its bytes (LNK-006, LNK-019).

use std::{net::IpAddr, path::Path};

use super::{LinkPath, model::ListedDevice, socket::Control, wire::Request};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Traffic {
    /// The host of its device in the hub.
    pub address: IpAddr,
    pub path: LinkPath,
    /// The bytes from the hub to the device since the hub link started; `None` for an older link.
    pub sent: Option<u64>,
    /// The bytes from the device to the hub since the hub link started; `None` for an older link.
    pub received: Option<u64>,
}

/// # Errors
/// A fixed fault word for the log (LOG-007).
pub async fn traffic(control: &Path) -> Result<Vec<Traffic>, &'static str> {
    let listed: Vec<ListedDevice> = Control::of_hub(control.to_owned())
        .call(Request::DevicesList)
        .await
        .map_err(|error| error.fault())?;
    let traffic = listed.into_iter().map(|device| Traffic {
        address: device.address,
        path: device.path,
        sent: device.sent,
        received: device.received,
    });
    Ok(traffic.collect())
}
