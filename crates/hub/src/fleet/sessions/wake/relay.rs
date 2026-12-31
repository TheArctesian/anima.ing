//! The wake relay runs fixed commands only (D-4, CHK-012): one read of its IPv4 interfaces (a
//! read, MET-002), then `wakeonlan` once for each of their broadcast addresses (RA-075). When it
//! finds no broadcast address it runs `wakeonlan` with the MAC address alone, as before RA-075.

use std::{net::Ipv4Addr, time::Duration};

use daemon_core::readings::network::{self, Ipv4Network};

use super::Error;
use crate::fleet::{
    devices::{Device, MacAddress, OperatingSystem},
    ssh::{FixedCommand, SshLink},
};

const PROGRAM: &str = "wakeonlan";

/// A parser of the output of a read of the interfaces.
type Addresses = fn(&[u8]) -> Vec<(String, Ipv4Network)>;
/// `wakeonlan` sends one UDP broadcast; ten seconds leaves room for a slow relay. The read of
/// the interfaces has the same limit.
pub(super) const LIMIT: Duration = Duration::from_secs(10);

/// A device that is off cannot wake itself, so it is never its own relay.
pub(super) fn chosen(device: &Device, relay: Option<Device>) -> Result<Device, Error> {
    let relay = relay.ok_or(Error::NoRelay)?;
    if relay.id == device.id {
        return Err(Error::RelayIsDevice);
    }
    Ok(relay)
}

/// Sent when one `wakeonlan` succeeds; else the error of the first that failed.
pub(super) async fn send(link: &mut SshLink, relay: &Device, mac: MacAddress) -> Result<(), Error> {
    let broadcasts = broadcasts(link, relay).await;
    if broadcasts.is_empty() {
        return run(link, &FixedCommand::new(PROGRAM).mac(mac)).await;
    }
    let mut first_failure = None;
    let mut sent = false;
    for broadcast in broadcasts {
        let command = FixedCommand::new(PROGRAM)
            .arg("-i")
            .ipv4(broadcast)
            .mac(mac);
        match run(link, &command).await {
            Ok(()) => sent = true,
            Err(error) => {
                first_failure.get_or_insert(error);
            }
        }
    }
    match first_failure {
        Some(error) if !sent => Err(error),
        _ => Ok(()),
    }
}

/// The output is dropped unread (LOG-007).
async fn run(link: &mut SshLink, command: &FixedCommand) -> Result<(), Error> {
    let output = link.run(command, LIMIT).await.map_err(Error::Link)?;
    if output.exit_status == Some(0) {
        Ok(())
    } else {
        Err(Error::NotSent)
    }
}

/// The broadcast addresses of the relay's own local networks; none when its system has no fixed
/// read or the read fails. The output only goes to the parser (LOG-007).
async fn broadcasts(link: &mut SshLink, relay: &Device) -> Vec<Ipv4Addr> {
    let (command, addresses): (FixedCommand, Addresses) = match relay.os {
        OperatingSystem::Macos => (FixedCommand::new("ifconfig"), network::macos::addresses),
        OperatingSystem::Linux | OperatingSystem::Other => {
            let mut command = FixedCommand::new("ip");
            for arg in network::linux::IP_ARGS {
                command = command.arg(arg);
            }
            (command, network::linux::addresses)
        }
        OperatingSystem::Windows | OperatingSystem::Ipados | OperatingSystem::Android => {
            return Vec::new();
        }
    };
    match link.run(&command, LIMIT).await {
        Ok(output) if output.exit_status == Some(0) && !output.cut => {
            network::relay_broadcasts(addresses(&output.stdout))
        }
        Ok(_) => Vec::new(),
        Err(error) => {
            tracing::debug!(domain = "sessions", %error, "the interfaces of the wake relay were not read");
            Vec::new()
        }
    }
}
