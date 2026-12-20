//! The network interfaces that the daemon of a device reported (RA-075, TRL-004; K8 Section 4):
//! the MAC address that the hub may take from them, and whether two devices share a network.

use daemon_core::readings::network::hardware_text;
pub use daemon_core::readings::{InterfaceKind, NetworkInterface};

use super::MacAddress;

/// The MAC address of the wired interface that carries the default route; `None` when no
/// interface qualifies (RA-075). A wireless, virtual, bridge, VPN or Docker interface never
/// qualifies, and the daemon sends no randomized address.
#[must_use]
pub fn reported_mac(found: &[NetworkInterface]) -> Option<MacAddress> {
    found
        .iter()
        .filter(|interface| interface.kind == InterfaceKind::Wired && interface.default_route)
        .find_map(|interface| hardware_text(interface.mac?).parse().ok())
}

/// Whether a wired or wireless interface of `sender` has the same local IPv4 network as one of
/// `target` (TRL-004), so that a broadcast of the sender reaches the target. A tunnel, a VPN, a
/// bridge, a container network, a link-local network, 100.64.0.0/10 and 198.18.0.0/15 never
/// count.
#[must_use]
pub fn share_network(sender: &[NetworkInterface], target: &[NetworkInterface]) -> bool {
    let target: Vec<_> = local_networks(target).collect();
    local_networks(sender).any(|network| target.iter().any(|other| network.shares(*other)))
}

fn local_networks(
    found: &[NetworkInterface],
) -> impl Iterator<Item = daemon_core::readings::Ipv4Network> + '_ {
    found
        .iter()
        .filter(|interface| interface.kind != InterfaceKind::Virtual)
        .flat_map(|interface| interface.ipv4.iter().copied())
        .filter(|network| network.is_local_network())
}

#[cfg(test)]
mod tests;
