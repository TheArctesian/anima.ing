//! The network rule of the build user (PRO-064): the rules of one anchor of the firewall of macOS
//! (`pf`) refuse each packet of a socket of the build user to a denied range, to an address of the
//! hub, and to an address of the Mac or the network of one of its interfaces. The program loads them
//! at its start and again when these addresses change or the rules are gone, and sets the firewall
//! on when it is off.

use std::{
    fs::{self, OpenOptions},
    io::Write as _,
    net::IpAddr,
    os::unix::fs::OpenOptionsExt as _,
    path::Path,
    process::Stdio,
    time::Duration,
};

use daemon_core::work::native::{ANCHOR, Network, ROOT, anchor};
use nix::{
    ifaddrs::{InterfaceAddress, getifaddrs},
    net::if_::InterfaceFlags,
};
use tokio::process::Command;

use super::Context;

const PFCTL: &str = "/sbin/pfctl";

/// The file of the rules, in the folder of the program that only root can write.
const RULES: &str = "anchor.conf";

/// The longest run of `pfctl`.
const PFCTL_WAIT: Duration = Duration::from_secs(30);

/// The line of `pfctl -s info` when the firewall is on.
const ENABLED: &str = "Status: Enabled";

/// The start of the one rule of the anchor, as `pfctl -s rules` shows it.
const RULE: &str = "block return out quick";

/// The standard output of `pfctl` with `arguments`; `None` when it failed.
async fn pfctl(arguments: &[&str]) -> Option<String> {
    let mut command = Command::new(PFCTL);
    command
        .args(arguments)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let output = tokio::time::timeout(PFCTL_WAIT, command.output())
        .await
        .ok()?
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

fn write_rules(text: &str) -> std::io::Result<()> {
    let path = Path::new(ROOT).join(RULES);
    if let Err(error) = fs::remove_file(&path)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(error);
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

/// The address of one interface of the Mac and the length of the prefix of its network; `None`
/// for the loopback interface, which is in the fixed ranges, and for an entry with no address.
fn of_interface(interface: &InterfaceAddress) -> Option<(IpAddr, u32)> {
    if interface.flags.contains(InterfaceFlags::IFF_LOOPBACK) {
        return None;
    }
    let (address, netmask) = (interface.address.as_ref()?, interface.netmask.as_ref()?);
    if let (Some(address), Some(netmask)) = (address.as_sockaddr_in(), netmask.as_sockaddr_in()) {
        return Some((
            IpAddr::V4(address.ip()),
            u32::from(netmask.ip()).count_ones(),
        ));
    }
    let (address, netmask) = (address.as_sockaddr_in6()?, netmask.as_sockaddr_in6()?);
    Some((
        IpAddr::V6(address.ip()),
        u128::from(netmask.ip()).count_ones(),
    ))
}

/// The networks that a job must not reach besides the fixed ranges: each address of `hub`, and each
/// address of an interface of the Mac with the network of that interface, so that a job reaches no
/// service of the Mac and no device of its networks by a public address either. `None` when the
/// interfaces cannot be read.
#[must_use]
pub fn blocked(hub: &[IpAddr]) -> Option<Vec<Network>> {
    let mut networks: Vec<Network> = hub.iter().copied().map(Network::host).collect();
    for (address, bits) in getifaddrs()
        .ok()?
        .filter_map(|interface| of_interface(&interface))
    {
        networks.push(Network::host(address));
        networks.push(Network::new(address, u8::try_from(bits).unwrap_or(u8::MAX)));
    }
    networks.sort_unstable();
    networks.dedup();
    Some(networks)
}

/// Loads the rules for the build user `uid` and the networks `blocked`, and sets the firewall on
/// when it is off. True when each step succeeded.
pub async fn load(uid: u32, blocked: &[Network]) -> bool {
    if write_rules(&anchor(uid, blocked)).is_err() {
        return false;
    }
    let rules = Path::new(ROOT).join(RULES);
    let Some(rules) = rules.to_str() else {
        return false;
    };
    if pfctl(&["-a", ANCHOR, "-f", rules]).await.is_none() {
        return false;
    }
    is_on().await || pfctl(&["-E"]).await.is_some()
}

async fn is_on() -> bool {
    pfctl(&["-s", "info"])
        .await
        .is_some_and(|text| text.lines().any(|line| line.starts_with(ENABLED)))
}

/// Whether the firewall is on and the anchor holds its rule.
pub async fn in_force() -> bool {
    is_on().await
        && pfctl(&["-a", ANCHOR, "-s", "rules"])
            .await
            .is_some_and(|text| text.contains(RULE))
}

/// Whether the rule is in force with the networks `blocked` of [`blocked`]; loads it first when
/// the networks changed or the rule is not in force.
pub async fn in_force_for(context: &Context, blocked: &[Network]) -> bool {
    let mut loaded = context.loaded.lock().await;
    if loaded.as_deref() != Some(blocked) || !in_force().await {
        *loaded = None;
        if !load(context.user.uid, blocked).await {
            return false;
        }
        *loaded = Some(blocked.to_vec());
    }
    in_force().await
}
