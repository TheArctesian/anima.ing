//! The network interfaces of this computer for its report (RA-075, TRL-004): fixed files and
//! fixed commands only (MET-002); the parsing is in `daemon_core`. No log line holds a MAC
//! address or an IP address (LOG-007).

use std::time::Duration;

use daemon_core::readings::network::{self, NetworkInterface};

use super::{Platform, command::FixedCommand};

const fn fixed(program: &'static str, args: &'static [&'static str]) -> FixedCommand {
    FixedCommand {
        program,
        args,
        limit: Duration::from_secs(2),
        keep_cut_output: false,
    }
}

const IP: FixedCommand = fixed("ip", &network::linux::IP_ARGS);
const IFCONFIG: FixedCommand = fixed("/sbin/ifconfig", &[]);
const ROUTE: FixedCommand = fixed("/sbin/route", &network::macos::ROUTE_ARGS);
const NETWORKSETUP: FixedCommand =
    fixed("/usr/sbin/networksetup", &network::macos::NETWORKSETUP_ARGS);

/// `None` when the computer's list of interfaces could not be read, which is not the same as a
/// computer with none.
pub async fn network(platform: Platform) -> Option<Vec<NetworkInterface>> {
    match platform {
        Platform::Linux => linux().await,
        Platform::Macos => macos().await,
        #[cfg(windows)]
        Platform::Windows => None,
    }
}

async fn linux() -> Option<Vec<NetworkInterface>> {
    let cards = tokio::task::spawn_blocking(cards).await.ok()??;
    let routes = tokio::fs::read(network::linux::ROUTES).await.ok();
    let addresses = output(&IP).await;
    Some(network::linux::interfaces(
        &cards,
        addresses.as_deref(),
        routes.as_deref(),
    ))
}

/// What `/sys/class/net` says about each interface.
fn cards() -> Option<Vec<network::linux::Card>> {
    let root = std::path::Path::new(network::linux::SYS_CLASS_NET);
    let entries = std::fs::read_dir(root).ok()?;
    let cards = entries.flatten().filter_map(|entry| {
        let name = entry.file_name().to_str()?.to_owned();
        let folder = root.join(&name);
        let text = |file: &str| std::fs::read_to_string(folder.join(file)).ok();
        Some(network::linux::Card {
            hardware_type: text("type").and_then(|kind| kind.trim().parse().ok()),
            address: text("address").map(|address| address.trim().to_owned()),
            wireless: folder.join("wireless").exists() || folder.join("phy80211").exists(),
            bridge: folder.join("bridge").exists(),
            device: folder.join("device").exists(),
            name,
        })
    });
    Some(cards.collect())
}

async fn macos() -> Option<Vec<NetworkInterface>> {
    let (listed, ports, route) =
        tokio::join!(output(&IFCONFIG), output(&NETWORKSETUP), output(&ROUTE));
    Some(network::macos::interfaces(
        &listed?,
        ports.as_deref(),
        route.as_deref(),
    ))
}

/// The program's name and failure only go to the log, never its output.
async fn output(command: &FixedCommand) -> Option<Vec<u8>> {
    match command.run().await {
        Ok(bytes) => Some(bytes),
        Err(error) => {
            tracing::debug!(%error, "a reader of the network interfaces gave nothing");
            None
        }
    }
}
