//! What EC2 answers about types, keys and servers.

use serde::Deserialize;

use super::query::Page;
use crate::{Server, ServerState};

/// EC2 puts each row of a list in an `item`; an empty list is an empty element.
#[derive(Deserialize)]
pub struct List<T> {
    #[serde(rename = "item", default = "Vec::new")]
    pub items: Vec<T>,
}

#[derive(Deserialize)]
pub struct Types {
    #[serde(rename = "instanceTypeSet")]
    types: List<RawType>,
    #[serde(rename = "nextToken")]
    next: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawType {
    pub instance_type: String,
    pub v_cpu_info: Cores,
    pub memory_info: Memory,
}

#[derive(Deserialize)]
pub struct Cores {
    #[serde(rename = "defaultVCpus")]
    pub count: u32,
}

#[derive(Deserialize)]
pub struct Memory {
    #[serde(rename = "sizeInMiB")]
    pub megabytes: u32,
}

impl Page for Types {
    type Row = RawType;

    fn split(self) -> (Vec<RawType>, Option<String>) {
        (self.types.items, self.next)
    }
}

#[derive(Deserialize)]
pub struct Keys {
    #[serde(rename = "keySet")]
    pub keys: List<RawKey>,
}

#[derive(Deserialize)]
pub struct RawKey {
    #[serde(rename = "keyName")]
    pub name: String,
}

/// The answer to an order.
#[derive(Deserialize)]
pub struct Made {
    #[serde(rename = "instancesSet")]
    pub instances: List<MadeInstance>,
}

#[derive(Deserialize)]
pub struct MadeInstance {
    #[serde(rename = "instanceId")]
    pub id: String,
}

#[derive(Deserialize)]
pub struct Instances {
    #[serde(rename = "reservationSet")]
    reservations: List<Reservation>,
    #[serde(rename = "nextToken")]
    next: Option<String>,
}

#[derive(Deserialize)]
struct Reservation {
    #[serde(rename = "instancesSet")]
    instances: List<Instance>,
}

#[derive(Deserialize)]
pub struct Instance {
    #[serde(rename = "instanceId")]
    pub id: String,
    #[serde(rename = "instanceState")]
    state: State,
    #[serde(rename = "instanceType")]
    kind: String,
    #[serde(rename = "ipAddress")]
    address: Option<String>,
    #[serde(rename = "tagSet")]
    tags: Option<List<Tag>>,
}

#[derive(Deserialize)]
struct State {
    name: String,
}

#[derive(Deserialize)]
struct Tag {
    key: String,
    #[serde(default)]
    value: String,
}

impl Page for Instances {
    type Row = Instance;

    fn split(self) -> (Vec<Instance>, Option<String>) {
        let rows = (self.reservations.items.into_iter())
            .flat_map(|one| one.instances.items)
            .collect();
        (rows, self.next)
    }
}

impl Instance {
    /// `None` for a deleted one, which EC2 still shows for about an hour.
    pub fn server(self, region: &str) -> Option<Server> {
        let state = match self.state.name.as_str() {
            "terminated" => return None,
            "pending" => ServerState::Starting,
            "running" => ServerState::Running,
            "stopping" | "stopped" => ServerState::Off,
            _ => ServerState::Other,
        };
        let tags = self.tags.map_or_else(Vec::new, |tags| tags.items);
        let name = tags.into_iter().find(|tag| tag.key == "Name");
        Some(Server {
            name: (name.map(|tag| tag.value).filter(|name| !name.is_empty()))
                .unwrap_or_else(|| self.id.clone()),
            id: self.id,
            state,
            location: region.to_owned(),
            server_type: self.kind,
            address: self.address.filter(|address| !address.is_empty()),
        })
    }
}
