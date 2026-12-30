//! The virtual machines that Proxmox has, and how one is destroyed.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use super::Proxmox;
use crate::{Method, ProviderError, Server, ServerState, error::clean, rest::part};

/// How often a delete asks for a task. It cannot sleep between, so more would not help.
const POLLS: u8 = 5;

pub type Config = BTreeMap<String, Value>;

/// A virtual machine, a container or a template of either.
#[derive(Deserialize)]
pub struct Guest {
    vmid: Value,
    #[serde(rename = "type")]
    kind: String,
    pub node: String,
    name: Option<String>,
    status: Option<String>,
    template: Option<Value>,
    lock: Option<String>,
    maxcpu: Option<f64>,
    maxmem: Option<f64>,
    maxdisk: Option<f64>,
}

#[derive(Deserialize)]
struct Status {
    status: String,
}

/// Proxmox writes a number as a number or as text.
pub fn text(value: &Value) -> String {
    (value.as_str()).map_or_else(|| value.to_string(), str::to_owned)
}

fn is_on(value: Option<&Value>) -> bool {
    value.is_some_and(|value| matches!(text(value).as_str(), "1" | "true"))
}

/// `id` when it is the number of a virtual machine.
pub fn number(id: &str) -> Result<&str, ProviderError> {
    if (3..=9).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_digit()) {
        Ok(id)
    } else {
        Err(ProviderError::NotFound)
    }
}

impl Guest {
    pub fn id(&self) -> String {
        text(&self.vmid)
    }

    pub fn name(&self) -> String {
        (self.name.as_deref()).map_or_else(|| format!("VM {}", self.id()), clean)
    }

    pub fn is_template(&self) -> bool {
        self.kind == "qemu" && is_on(self.template.as_ref())
    }

    pub fn is_server(&self) -> bool {
        self.kind == "qemu" && !is_on(self.template.as_ref())
    }

    pub fn path(&self) -> Result<String, ProviderError> {
        let id = self.id();
        Ok(format!("nodes/{}/qemu/{}", part(&self.node)?, number(&id)?))
    }

    pub fn server(self) -> Server {
        const GIGABYTE: f64 = 1_073_741_824.0;
        Server {
            id: self.id(),
            name: self.name(),
            state: match (self.lock.as_deref(), self.status.as_deref()) {
                (Some("clone" | "create"), _) => ServerState::Starting,
                (Some("destroyed"), _) => ServerState::Other,
                (_, Some("running")) => ServerState::Running,
                (_, Some("stopped")) => ServerState::Off,
                _ => ServerState::Other,
            },
            server_type: format!(
                "{} cores, {:.1} GB memory, {:.0} GB disk",
                self.maxcpu.unwrap_or_default(),
                self.maxmem.unwrap_or_default() / GIGABYTE,
                self.maxdisk.unwrap_or_default() / GIGABYTE
            ),
            location: self.node,
            address: None,
        }
    }
}

impl Proxmox<'_> {
    pub(super) async fn guests(&self) -> Result<Vec<Guest>, ProviderError> {
        self.api.get("cluster/resources?type=vm").await
    }

    /// The guest `id` on whichever node has it now. Proxmox leaves out what the token cannot see,
    /// so a missing guest counts as gone only when its number is free.
    pub(super) async fn guest(&self, id: &str) -> Result<Option<Guest>, ProviderError> {
        let id = number(id)?;
        let guests = self.guests().await?;
        if let Some(guest) = guests.into_iter().find(|guest| guest.id() == id) {
            return Ok(Some(guest));
        }
        let path = format!("cluster/nextid?vmid={id}");
        match self.api.get::<Value>(&path).await {
            Err(ProviderError::Refused(words)) if words.contains("already") => {
                Err(ProviderError::NotAllowed(format!(
                    "The token cannot see VM {id}. Give it the privilege VM.Audit."
                )))
            }
            // A cluster can also refuse a free number: one below its range, or one used before.
            Ok(_) | Err(ProviderError::Refused(_)) => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub(super) async fn is_running(&self, path: &str) -> Result<bool, ProviderError> {
        let now: Status = self.api.get(&format!("{path}/status/current")).await?;
        Ok(now.status == "running")
    }

    /// Stops it, then destroys it with its disks. [`ProviderError::Busy`] while Proxmox still does
    /// one of the two: the next call goes on from there.
    pub(super) async fn destroy(&self, guest: &Guest) -> Result<(), ProviderError> {
        if guest.kind != "qemu" {
            return Err(refused("It is a container, and Anima deletes only a VM."));
        }
        let path = guest.path()?;
        match self.stop_and_destroy(&path).await {
            Err(ProviderError::NotFound) => Ok(()),
            other => other,
        }
    }

    async fn stop_and_destroy(&self, path: &str) -> Result<(), ProviderError> {
        // The list of the cluster can be some seconds old, so the VM itself says what it is.
        let config: Config = self.api.get(&format!("{path}/config")).await?;
        if is_on(config.get("template")) {
            return Err(refused("It is a template, and Anima deletes only a VM."));
        }
        // Read before the stop: Proxmox would stop the VM and only then refuse to destroy it.
        if is_on(config.get("protection")) {
            return Err(refused("Its protection is on. Turn it off in Proxmox."));
        }
        if (config.get("lock")).is_some_and(|lock| text(lock) != "destroyed") {
            return Err(ProviderError::Busy);
        }
        if self.is_running(path).await? {
            let stop = format!("{path}/status/stop");
            let task = self.api.task(Method::Post, &stop, &[]).await?;
            self.finished(&task).await?;
        }
        let gone = format!("{path}?purge=1");
        let task = self.api.task(Method::Delete, &gone, &[]).await?;
        self.finished(&task).await
    }

    async fn finished(&self, task: &str) -> Result<(), ProviderError> {
        for _ in 0..POLLS {
            if self.api.is_done(task).await? {
                return Ok(());
            }
        }
        Err(ProviderError::Busy)
    }
}

fn refused(words: &str) -> ProviderError {
    ProviderError::Refused(words.to_owned())
}
