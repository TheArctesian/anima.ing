//! A projection of the Hub-validated Catalogue Compose file, without interpolation.

use compose_rules::{Node, read_document};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Protocol {
    Tcp,
    Udp,
    Sctp,
}

impl Protocol {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "tcp" => Some(Self::Tcp),
            "udp" => Some(Self::Udp),
            "sctp" => Some(Self::Sctp),
            _ => None,
        }
    }
}

impl std::fmt::Display for Protocol {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Tcp => "tcp",
            Self::Udp => "udp",
            Self::Sctp => "sctp",
        })
    }
}

#[derive(Clone, Copy, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize)]
pub(super) struct Port {
    pub(super) port: u16,
    pub(super) protocol: Protocol,
}

impl std::fmt::Display for Port {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}/{}", self.port, self.protocol)
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Requirements {
    pub(super) published_ports: Vec<Port>,
    pub(super) volumes: Vec<String>,
    pub(super) bind_mount_count: usize,
}

impl Requirements {
    pub(super) fn read(file: &str) -> Option<Self> {
        let document = read_document(file).ok()?;
        let services = document.get("services")?.entries()?;
        let volumes = entries(document.get("volumes"))?
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        let mut published_ports = Vec::new();
        let mut bind_mount_count = 0;
        for (_, service) in services {
            service.entries()?;
            for port in list(service.get("ports"))? {
                port.entries()?;
                if let Some(published) = port.get("published") {
                    let port_number = published.text()?.parse().ok()?;
                    let protocol = match port.get("protocol") {
                        Some(protocol) => Protocol::from_name(protocol.text()?)?,
                        None => Protocol::Tcp,
                    };
                    published_ports.push(Port {
                        port: port_number,
                        protocol,
                    });
                }
            }
            for mount in list(service.get("volumes"))? {
                match mount.get("type")?.text()? {
                    "bind" => bind_mount_count += 1,
                    "volume" | "tmpfs" => {}
                    _ => return None,
                }
            }
        }
        published_ports.sort_unstable();
        published_ports.dedup();
        Some(Self {
            published_ports,
            volumes,
            bind_mount_count,
        })
    }
}

fn entries(node: Option<&Node>) -> Option<&[(String, Node)]> {
    node.map_or(Some(&[]), Node::entries)
}

fn list(node: Option<&Node>) -> Option<&[Node]> {
    match node {
        Some(Node::List(items)) => Some(items),
        Some(_) => None,
        None => Some(&[]),
    }
}

pub(super) fn inspect(binding: &str, port: Port) -> Option<bool> {
    let Some((host, internal)) = binding.split_once("->") else {
        return Some(false);
    };
    let (_, protocol) = internal.rsplit_once('/')?;
    let (_, published) = host.rsplit_once(':')?;
    let (start, end) = published.split_once('-').unwrap_or((published, published));
    let start: u16 = start.parse().ok()?;
    let end: u16 = end.parse().ok()?;
    let protocol = Protocol::from_name(protocol)?;
    (start <= end).then_some(port.protocol == protocol && (start..=end).contains(&port.port))
}
