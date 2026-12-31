//! An instance as Compute Engine writes it.

use std::collections::HashMap;

use serde::Deserialize;

use crate::{ProviderError, Server, ServerState};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Instances {
    /// By the zone.
    #[serde(default)]
    pub items: HashMap<String, InZone>,
    pub next_page_token: Option<String>,
}

#[derive(Deserialize)]
pub struct InZone {
    #[serde(default)]
    pub instances: Vec<Instance>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Instance {
    id: String,
    name: String,
    zone: String,
    machine_type: String,
    status: String,
    #[serde(default)]
    network_interfaces: Vec<Interface>,
    #[serde(default)]
    disks: Vec<Disk>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Interface {
    #[serde(default)]
    access_configs: Vec<Access>,
}

#[derive(Deserialize)]
struct Access {
    #[serde(rename = "natIP")]
    address: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Disk {
    device_name: Option<String>,
    #[serde(default)]
    boot: bool,
    #[serde(default)]
    auto_delete: bool,
}

/// The zone and the number of a server. Its name does not name it: a later server can have the
/// name too.
pub struct Place<'a> {
    pub zone: &'a str,
    pub number: &'a str,
}

impl<'a> Place<'a> {
    pub fn read(id: &'a str) -> Result<Self, ProviderError> {
        let (zone, number) = id.split_once('.').ok_or(ProviderError::NotFound)?;
        let zoned = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
        let digits = !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit());
        if zone.is_empty() || !zone.bytes().all(zoned) || !digits {
            return Err(ProviderError::NotFound);
        }
        Ok(Self { zone, number })
    }
}

/// The last part of the address by which Google names a thing.
fn last(address: &str) -> &str {
    address.rsplit('/').next().unwrap_or_default()
}

impl Instance {
    /// The name of the first disk when it would stay after a delete of the server.
    pub fn disk_that_stays(&self) -> Option<&str> {
        let disk = self.disks.iter().find(|disk| disk.boot)?;
        (!disk.auto_delete)
            .then_some(disk.device_name.as_deref())
            .flatten()
    }

    pub fn server(self) -> Server {
        let zone = last(&self.zone);
        Server {
            id: format!("{zone}.{}", self.id),
            name: self.name,
            state: match self.status.as_str() {
                "RUNNING" => ServerState::Running,
                "PENDING" | "PROVISIONING" | "STAGING" | "REPAIRING" => ServerState::Starting,
                "SUSPENDING" | "SUSPENDED" | "TERMINATED" => ServerState::Off,
                _ => ServerState::Other,
            },
            location: zone.to_owned(),
            server_type: last(&self.machine_type).to_owned(),
            address: (self.network_interfaces.into_iter())
                .flat_map(|one| one.access_configs)
                .find_map(|one| one.address),
        }
    }
}
