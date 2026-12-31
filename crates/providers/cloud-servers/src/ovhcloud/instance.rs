//! An instance as `OVHcloud` writes it.

use serde::Deserialize;

use crate::{Server, ServerState};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Instance {
    pub id: String,
    name: String,
    region: String,
    status: String,
    flavor_id: Option<String>,
    pub flavor: Option<FlavorName>,
    #[serde(default)]
    ip_addresses: Vec<Address>,
}

#[derive(Deserialize)]
pub struct FlavorName {
    name: String,
}

#[derive(Deserialize)]
struct Address {
    ip: String,
    #[serde(rename = "type")]
    kind: String,
    version: u8,
}

impl Instance {
    pub fn is_there(&self) -> bool {
        !matches!(self.status.as_str(), "DELETED" | "SOFT_DELETED")
    }

    /// `names` has the identifier and the name of flavors, for an instance that came without.
    pub fn server(self, names: &[(String, String)]) -> Server {
        let flavor = self.flavor_id.unwrap_or_default();
        let known = names.iter().find(|(id, _)| *id == flavor);
        let known = known.map(|(_, name)| name.clone());
        Server {
            id: self.id,
            name: self.name,
            state: state(&self.status),
            location: self.region,
            server_type: (self.flavor.map(|flavor| flavor.name))
                .or(known)
                .unwrap_or(flavor),
            address: (self.ip_addresses.into_iter())
                .find(|one| one.kind == "public" && one.version == 4)
                .map(|one| one.ip),
        }
    }
}

fn state(status: &str) -> ServerState {
    match status {
        "ACTIVE" | "PASSWORD" | "SNAPSHOTTING" | "VERIFY_RESIZE" => ServerState::Running,
        "BUILD" | "BUILDING" | "REBOOT" | "HARD_REBOOT" | "REBUILD" | "RESUMING" | "UNSHELVING" => {
            ServerState::Starting
        }
        "SHUTOFF" | "STOPPED" | "PAUSED" | "SUSPENDED" | "SHELVED" | "SHELVED_OFFLOADED" => {
            ServerState::Off
        }
        _ => ServerState::Other,
    }
}
