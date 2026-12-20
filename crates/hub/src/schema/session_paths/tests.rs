//! The path of a live session from the link and the VPN (RA-067, TRL-005).

use std::net::Ipv4Addr;

use uuid::Uuid;

use super::{link_route, vpn_route};
use crate::{
    fleet::{
        link::{LinkPath, LinkRoute},
        sessions::{Route, SessionNetwork, SessionPath},
        vpn::{KeyState, Role, RouteState, SitePath, VpnNode, VpnPath},
    },
    ids::{DeviceId, SiteId},
};

fn device(n: u128) -> DeviceId {
    DeviceId::from(Uuid::from_u128(n))
}

fn node(of: Option<DeviceId>, path: VpnPath, relay: Option<&str>) -> VpnNode {
    VpnNode {
        key: String::new(),
        name: "node".to_owned(),
        address: Ipv4Addr::new(100, 64, 0, 9),
        os: "linux".to_owned(),
        role: Role::Daemon,
        tags: Vec::new(),
        routes: Vec::new(),
        waiting_routes: Vec::new(),
        online: true,
        last_seen: None,
        key_expiry: None,
        key_state: KeyState::Valid,
        device: of.map(|id| (id, "desk".to_owned())),
        in_anima: true,
        path,
        relay_region: relay.map(str::to_owned),
        unknown_reads: 0,
    }
}

fn relayed(network: SessionNetwork, relay: &str) -> Route {
    Route {
        path: SessionPath::Relayed,
        network,
        relay: Some(relay.to_owned()),
    }
}

#[test]
fn ra_067_a_relayed_device_of_the_link_names_its_relay() {
    let route = LinkRoute {
        path: LinkPath::Relayed,
        relay: Some("fra".to_owned()),
    };
    assert_eq!(
        link_route(route),
        Some(relayed(SessionNetwork::Link, "fra"))
    );
}

#[test]
fn ra_067_a_direct_device_of_the_link_has_no_relay_and_one_not_connected_no_path() {
    let direct = LinkRoute {
        path: LinkPath::Direct,
        relay: Some("fra".to_owned()),
    };
    let route = link_route(direct).expect("a path");
    assert_eq!((route.path, route.relay), (SessionPath::Direct, None));
    let none = LinkRoute {
        path: LinkPath::None,
        relay: None,
    };
    assert_eq!(link_route(none), None);
}

#[test]
fn ra_067_the_vpn_gives_the_node_of_the_device_and_a_peer_relay_counts_as_relayed() {
    let nodes = [
        node(Some(device(2)), VpnPath::Direct, None),
        node(Some(device(1)), VpnPath::PeerRelay, Some("ams")),
    ];
    let route = vpn_route(&nodes, &[], device(1), None);
    assert_eq!(route, Some(relayed(SessionNetwork::Vpn, "ams")));
}

#[test]
fn ra_067_a_device_with_no_node_of_its_own_takes_the_router_of_its_site() {
    let site = SiteId::from(Uuid::from_u128(7));
    let nodes = [node(None, VpnPath::Relayed, Some("nyc"))];
    let sites = [SitePath {
        site,
        router: Some(0),
        state: RouteState::Serving,
        has_ping_check: false,
        waiting_router: None,
    }];
    assert_eq!(
        vpn_route(&nodes, &sites, device(1), Some(site)),
        Some(relayed(SessionNetwork::Vpn, "nyc"))
    );
    assert_eq!(vpn_route(&nodes, &sites, device(1), None), None);
}

#[test]
fn ra_067_an_unknown_vpn_path_is_no_path() {
    let nodes = [node(Some(device(1)), VpnPath::Unknown, None)];
    assert_eq!(vpn_route(&nodes, &[], device(1), None), None);
}
