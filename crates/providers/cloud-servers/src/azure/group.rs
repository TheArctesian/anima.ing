//! The resource group that each server of Anima has for itself. It holds the server, its disk, its
//! network and its address, so a delete of the group leaves nothing that Azure bills.

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};

use super::machine::Machine;
use crate::{
    FirstBoot, Order, ProviderError, Server, ServerState, aws::sign::sha256, error::clean,
};

/// On the group and on the server: the name of the group. A tag that was copied to a different
/// group does not match.
pub const GROUP_TAG: &str = "anima-group";
const SERVER_TAG: &str = "anima-server";
/// What the template makes beside the server, as the ends of the names.
const PARTS: [&str; 5] = ["", "-disk", "-nic", "-ip", "-nsg"];
const NETWORK: &str = "-network";

#[derive(Deserialize)]
pub struct Group {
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
    provisioning_state: Option<String>,
}

#[derive(Deserialize)]
pub struct Resource {
    name: String,
}

#[derive(Deserialize)]
pub struct Deployment {
    properties: Outcome,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Outcome {
    provisioning_state: String,
    error: Option<Fault>,
}

#[derive(Deserialize)]
struct Fault {
    #[serde(default)]
    message: String,
    #[serde(default)]
    details: Vec<Fault>,
}

impl Fault {
    /// The first cause: the outer words only say that the deployment failed.
    fn words(&self) -> &str {
        self.details.first().map_or(&self.message, Self::words)
    }
}

impl Deployment {
    /// Whether everything is made, or why not.
    pub fn is_done(&self) -> Result<bool, ProviderError> {
        match self.properties.provisioning_state.as_str() {
            "Succeeded" => Ok(true),
            "Failed" | "Canceled" => {
                let words = self.properties.error.as_ref().map_or("", Fault::words);
                Err(ProviderError::Refused(clean(words)))
            }
            _ => Ok(false),
        }
    }
}

/// The name of the group of an order. It follows from the one-use code in the user data, so no
/// second server gets it.
pub fn name_of(order: &Order, boot: &FirstBoot) -> String {
    let digest = sha256(boot.user_data.as_bytes());
    format!("anima-{}-{}", order.name, &digest[..8])
}

pub fn tags(group: &str, server: &str) -> Value {
    json!({ "anima": "device", GROUP_TAG: group, SERVER_TAG: server })
}

impl Group {
    pub fn is_of(&self, server: &str) -> bool {
        self.is_own() && self.tags.get(SERVER_TAG).is_some_and(|own| own == server)
    }

    pub fn is_own(&self) -> bool {
        let own = self.tags.get(GROUP_TAG);
        own.is_some_and(|own| own.eq_ignore_ascii_case(&self.name))
    }

    fn is_ending(&self) -> bool {
        self.properties.provisioning_state.as_deref() == Some("Deleting")
    }

    /// The server that Azure is making in it, or whose making failed. `None` for a group that
    /// ends.
    pub fn unmade(self) -> Option<Server> {
        if !self.is_own() || self.is_ending() {
            return None;
        }
        let name = self.tags.get(SERVER_TAG)?.clone();
        Some(Server {
            id: format!("{}/{name}", self.name),
            name,
            state: ServerState::Starting,
            location: self.location,
            server_type: String::new(),
            address: None,
        })
    }

    pub fn holds(&self, machine: &Machine) -> bool {
        let group = super::machine::group_of(&machine.id);
        group.is_some_and(|group| group.eq_ignore_ascii_case(&self.name))
    }
}

/// The first thing in the group of `server` that Anima did not make.
pub fn stranger<'a>(resources: &'a [Resource], server: &str) -> Option<&'a str> {
    let made = |name: &str| {
        let parts = PARTS.iter().chain([&NETWORK]);
        // Azure shows an extension as a part of its server.
        parts
            .map(|part| format!("{server}{part}"))
            .any(|own| own.eq_ignore_ascii_case(name))
            || name
                .split_once('/')
                .is_some_and(|(of, _)| of.eq_ignore_ascii_case(server))
    };
    (resources.iter().map(|one| one.name.as_str())).find(|name| !made(name))
}
