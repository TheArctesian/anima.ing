//! A virtual machine as Azure writes it.

use std::collections::HashMap;

use serde::Deserialize;

use super::group::GROUP_TAG;
use crate::{ProviderError, Server, ServerState};

#[derive(Deserialize)]
pub struct Machine {
    /// `/subscriptions/…/resourceGroups/GROUP/…/NAME`, in letters of any case.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    tags: HashMap<String, String>,
    #[serde(default)]
    properties: Properties,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Properties {
    vm_id: Option<String>,
    provisioning_state: Option<String>,
    hardware_profile: Option<Hardware>,
    storage_profile: Option<Storage>,
    network_profile: Option<Network>,
    instance_view: Option<View>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Hardware {
    vm_size: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Storage {
    os_disk: Option<Disk>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Disk {
    delete_option: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Network {
    #[serde(default)]
    network_interfaces: Vec<Named>,
}

#[derive(Deserialize)]
struct Named {
    id: String,
}

#[derive(Deserialize)]
struct View {
    #[serde(default)]
    statuses: Vec<Status>,
}

#[derive(Deserialize)]
struct Status {
    code: String,
}

#[derive(Deserialize)]
pub struct PublicAddress {
    #[serde(default)]
    properties: AddressProperties,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddressProperties {
    ip_address: Option<String>,
    /// The part of a network interface that has the address.
    ip_configuration: Option<Named>,
}

/// How Anima names a server of Azure.
#[derive(Debug, PartialEq, Eq)]
pub enum Place<'a> {
    /// In a group of its own, whose name no second server gets.
    Own { group: &'a str, name: &'a str },
    /// In a group of the person, where a later server can have the name: `number` tells them apart.
    Other {
        group: &'a str,
        name: &'a str,
        number: &'a str,
    },
}

impl<'a> Place<'a> {
    pub fn read(id: &'a str) -> Result<Self, ProviderError> {
        let parts: Vec<&str> = id.split('/').collect();
        match parts.as_slice() {
            [group, name] => Ok(Self::Own { group, name }),
            [group, name, number] => Ok(Self::Other {
                group,
                name,
                number,
            }),
            _ => Err(ProviderError::NotFound),
        }
    }
}

/// The name that follows `resourceGroups` in an identifier of Azure.
pub fn group_of(id: &str) -> Option<&str> {
    let mut parts = id.split('/');
    parts.find(|part| part.eq_ignore_ascii_case("resourceGroups"))?;
    parts.next()
}

impl Machine {
    /// `None` for one whose identifier Anima cannot read.
    fn place(&self) -> Option<String> {
        let group = group_of(&self.id)?;
        if let Some(own) = self.tags.get(GROUP_TAG)
            && own.eq_ignore_ascii_case(group)
        {
            return Some(format!("{own}/{}", self.name));
        }
        let number = self.properties.vm_id.as_ref()?.to_lowercase();
        Some(format!("{}/{}/{number}", group.to_lowercase(), self.name))
    }

    pub fn has_number(&self, number: &str) -> bool {
        let own = self.properties.vm_id.as_deref();
        own.is_some_and(|own| own.eq_ignore_ascii_case(number))
    }

    pub fn deletes_its_disk(&self) -> bool {
        let disk = (self.properties.storage_profile.as_ref()).and_then(|all| all.os_disk.as_ref());
        disk.is_some_and(|disk| disk.delete_option.as_deref() == Some("Delete"))
    }

    pub fn state(&self) -> ServerState {
        match self.properties.provisioning_state.as_deref() {
            Some("Creating") => return ServerState::Starting,
            Some("Deleting" | "Failed") => return ServerState::Other,
            _ => {}
        }
        let statuses = (self.properties.instance_view.as_ref()).map(|view| view.statuses.iter());
        let power = (statuses.into_iter().flatten())
            .find_map(|status| status.code.strip_prefix("PowerState/"));
        match power {
            Some("running") => ServerState::Running,
            Some("starting") => ServerState::Starting,
            Some("stopping" | "stopped" | "deallocating" | "deallocated") => ServerState::Off,
            _ => ServerState::Other,
        }
    }

    pub fn server(self, state: ServerState, addresses: &[PublicAddress]) -> Option<Server> {
        Some(Server {
            id: self.place()?,
            state,
            address: self.address(addresses),
            name: self.name,
            location: self.location,
            server_type: (self.properties.hardware_profile)
                .and_then(|hardware| hardware.vm_size)
                .unwrap_or_default(),
        })
    }

    fn address(&self, addresses: &[PublicAddress]) -> Option<String> {
        let interfaces = &self.properties.network_profile.as_ref()?.network_interfaces;
        let starts: Vec<String> = (interfaces.iter())
            .map(|one| format!("{}/", one.id.to_lowercase()))
            .collect();
        let is_its = |at: &Named| {
            let at = at.id.to_lowercase();
            starts.iter().any(|start| at.starts_with(start))
        };
        (addresses.iter())
            .find(|one| one.properties.ip_configuration.as_ref().is_some_and(is_its))
            .and_then(|one| one.properties.ip_address.clone())
    }
}
