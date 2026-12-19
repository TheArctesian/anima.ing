//! The path of a live session from the link (LNK-006) and the VPN (VPN-005), for the sessions
//! domain, which imports neither (RA-067, TRL-005).

use std::{net::IpAddr, path::PathBuf};

use crate::{
    fleet::{
        link::{self, LinkPath, LinkRoute},
        sessions::{Route, SessionNetwork, SessionPath, SessionPaths},
        vpn::{self, SitePath, VpnNode, VpnPath},
    },
    ids::{DeviceId, SiteId},
};

/// The link's control socket, when the hub has a link, and the hub's one VPN picture.
pub(super) struct LinkAndVpn {
    pub(super) control: Option<PathBuf>,
    pub(super) vpn: vpn::Feed,
}

#[async_trait::async_trait]
impl SessionPaths for LinkAndVpn {
    async fn through_link(&self, address: IpAddr) -> Option<Route> {
        let control = self.control.as_deref()?;
        match link::route(control, address).await {
            Ok(found) => found.and_then(link_route),
            Err(fault) => {
                tracing::debug!(fault, "the link did not give the path of a session");
                None
            }
        }
    }

    fn through_vpn(&self, device: DeviceId, site: Option<SiteId>) -> Option<Route> {
        let picture = self.vpn.latest()?;
        vpn_route(&picture.nodes, &picture.sites, device, site)
    }
}

/// A device the link does not reach now has no path; only a relayed path names its relay.
pub(super) fn link_route(route: LinkRoute) -> Option<Route> {
    let path = match route.path {
        LinkPath::Direct => SessionPath::Direct,
        LinkPath::Relayed => SessionPath::Relayed,
        LinkPath::None => return None,
    };
    let relay = route.relay.filter(|_| path == SessionPath::Relayed);
    Some(Route {
        path,
        network: SessionNetwork::Link,
        relay,
    })
}

/// The device's own node of the VPN first, else the router of its site (VPN-009); the nodes and
/// the sites of one VPN picture.
pub(super) fn vpn_route(
    nodes: &[VpnNode],
    sites: &[SitePath],
    device: DeviceId,
    site: Option<SiteId>,
) -> Option<Route> {
    let own = nodes
        .iter()
        .find(|node| node.device.as_ref().is_some_and(|(id, _)| *id == device));
    let router = || {
        let site = site?;
        let path = sites.iter().find(|path| path.site == site)?;
        nodes.get(path.router?)
    };
    let node = own.or_else(router)?;
    let path = match node.path {
        VpnPath::Direct => SessionPath::Direct,
        VpnPath::PeerRelay | VpnPath::Relayed => SessionPath::Relayed,
        VpnPath::Unknown => return None,
    };
    let relay = node
        .relay_region
        .clone()
        .filter(|_| path == SessionPath::Relayed);
    Some(Route {
        path,
        network: SessionNetwork::Vpn,
        relay,
    })
}

#[cfg(test)]
mod tests;
