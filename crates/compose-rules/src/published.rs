//! What an installed file shows of itself to the hub: its services and the ports that it
//! publishes past the machine itself (HOST-008, R-212). Pure.

use std::net::IpAddr;

use crate::Node;

/// A port that a service publishes on an address that other machines can reach.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    pub service: String,
    pub published: u16,
    /// `None` when the port is on each address of the machine.
    pub address: Option<IpAddr>,
}

/// The services of a file in the order of the file, and the TCP ports that leave the machine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Published {
    pub services: Vec<String>,
    pub ports: Vec<Port>,
}

/// Reads a file that passed the rules. A port on a loopback address, a UDP port and an entry
/// that the rules would refuse are left out.
#[must_use]
pub fn read(document: &Node) -> Published {
    let services = document
        .get("services")
        .and_then(Node::entries)
        .unwrap_or(&[]);
    let ports = services
        .iter()
        .flat_map(|(name, service)| {
            let entries = match service.get("ports") {
                Some(Node::List(entries)) => entries.as_slice(),
                _ => &[],
            };
            entries.iter().filter_map(move |entry| port(name, entry))
        })
        .collect();
    Published {
        services: services.iter().map(|(name, _)| name.clone()).collect(),
        ports,
    }
}

fn port(service: &str, entry: &Node) -> Option<Port> {
    let text = |key: &str| entry.get(key).and_then(Node::text);
    if !matches!(text("protocol"), None | Some("tcp")) {
        return None;
    }
    let published = text("published")?.parse::<u16>().ok()?;
    let address = match text("host_ip") {
        None => None,
        Some(address) => Some(address.parse::<IpAddr>().ok()?),
    };
    if address.is_some_and(|address| address.is_loopback()) {
        return None;
    }
    Some(Port {
        service: service.to_owned(),
        published,
        address: address.filter(|address| !address.is_unspecified()),
    })
}
