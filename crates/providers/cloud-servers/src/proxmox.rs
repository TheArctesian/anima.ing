//! Proxmox VE on the person's own machine: `https://pve.proxmox.com/pve-docs/api-viewer`. One
//! node or a cluster. A server is a QEMU virtual machine, cloned from a template of the person.
//!
//! The API takes no user data, so the install goes through the QEMU guest agent.

mod api;
mod form;
mod guest;
mod install;
mod making;

use async_trait::async_trait;
use serde::Deserialize;
use zeroize::Zeroizing;

use crate::{
    Caller, Connected, Credentials, Field, FieldFault, FirstBoot, Followed, Image, Location, Offer,
    Order, ProviderError, Server, ServerAccount, Started, rest::part,
};
use api::Api;
use guest::text;
use making::Stage;

pub const FIELDS: &[Field] = &[
    Field {
        key: "url",
        label: "Address",
        secret: false,
        required: false,
        help: "Leave it empty to use the address that the command prints. When this hub is not in the same network, give an https address that it can reach, for example https://pve.example.com:8006.",
        link: None,
        choices: &[],
        longest: 270,
        file: false,
    },
    Field::secret(
        "token",
        "API token",
        "In Proxmox, open Datacenter, Permissions, API Tokens and add one. Give it the roles PVEVMAdmin, PVEDatastoreUser and PVESDNUser on the path /, and write it as user@realm!tokenid=secret.",
    )
    .at("https://pve.proxmox.com/wiki/User_Management"),
    Field {
        key: "fingerprint",
        label: "Certificate fingerprint",
        secret: false,
        required: false,
        help: "The SHA-256 fingerprint of the certificate that Proxmox made for itself: open the node, then System, Certificates. Leave it empty for a certificate of a public authority.",
        link: None,
        choices: &[],
        longest: 95,
        file: false,
    },
];

/// The privileges to list, make and delete a virtual machine.
const PRIVILEGES: [&str; 10] = [
    "VM.Audit",
    "VM.Allocate",
    "VM.Clone",
    "VM.Config.CPU",
    "VM.Config.Memory",
    "VM.Config.Disk",
    "VM.Config.Options",
    "VM.Config.Cloudinit",
    "VM.PowerMgmt",
    "Datastore.AllocateSpace",
];

pub struct Proxmox<'a> {
    credentials: Credentials,
    api: Api<'a>,
}

#[derive(Deserialize)]
struct Node {
    node: String,
    status: String,
}

type Permissions =
    std::collections::BTreeMap<String, std::collections::BTreeMap<String, serde_json::Value>>;

impl<'a> Proxmox<'a> {
    pub fn open(credentials: Credentials, caller: &'a dyn Caller) -> Result<Self, FieldFault> {
        let api = Api::open(&credentials, caller)?;
        Ok(Self { credentials, api })
    }

    /// A token with no privileges reads empty lists and no error, so this asks what it can do.
    async fn check_privileges(&self) -> Result<(), ProviderError> {
        let paths: Permissions = self.api.get("access/permissions").await?;
        let has = |name: &str| paths.values().any(|given| given.contains_key(name));
        let mut missing: Vec<&str> = PRIVILEGES.into_iter().filter(|name| !has(name)).collect();
        // Proxmox VE 9 has a privilege for the guest agent; before it was a part of this one.
        if !has("VM.GuestAgent.Unrestricted") && !has("VM.Monitor") {
            missing.push("VM.GuestAgent.Unrestricted");
        }
        if missing.is_empty() {
            return Ok(());
        }
        Err(ProviderError::NotAllowed(format!(
            "The token does not have these privileges: {}.",
            missing.join(", ")
        )))
    }
}

#[async_trait]
impl ServerAccount for Proxmox<'_> {
    async fn connect(&self) -> Result<Connected, ProviderError> {
        let nodes: Vec<Node> = self.api.get("nodes").await?;
        self.check_privileges().await?;
        Ok(Connected {
            label: match nodes.as_slice() {
                [only] => crate::error::clean(&only.node),
                _ => self.api.host().to_owned(),
            },
            credentials: self.credentials.clone(),
        })
    }

    async fn offer(&self) -> Result<Offer, ProviderError> {
        let mut nodes: Vec<Node> = self.api.get("nodes").await?;
        nodes.retain(|node| node.status == "online");
        let images = (self.guests().await?.into_iter())
            .filter(|guest| guest.is_template() && nodes.iter().any(|one| one.node == guest.node))
            .map(|guest| Image {
                id: guest.id(),
                name: guest.name(),
                location: Some(guest.node),
            })
            .collect();
        Ok(Offer {
            locations: (nodes.into_iter())
                .map(|node| Location {
                    id: node.node.clone(),
                    name: node.node,
                })
                .collect(),
            images,
            ..Offer::default()
        })
    }

    async fn servers(&self) -> Result<Vec<Server>, ProviderError> {
        let guests = self.guests().await?.into_iter();
        Ok(guests
            .filter(guest::Guest::is_server)
            .map(guest::Guest::server)
            .collect())
    }

    async fn server(&self, id: &str) -> Result<Option<Server>, ProviderError> {
        let guest = self.guest(id).await?.filter(guest::Guest::is_server);
        Ok(guest.map(guest::Guest::server))
    }

    async fn create(&self, order: &Order, _boot: &FirstBoot) -> Result<Started, ProviderError> {
        let size = (order.size)
            .filter(|size| size.cores > 0 && size.memory_mb > 0)
            .ok_or_else(|| {
                ProviderError::Refused("Give the cores, the memory and the disk.".to_owned())
            })?;
        let template = (self.guest(&order.image).await?)
            .filter(guest::Guest::is_template)
            .ok_or_else(|| {
                ProviderError::Refused("That template is not in Proxmox any more.".to_owned())
            })?;
        let node = part(&order.location)?;
        let id = text(&self.api.get("cluster/nextid").await?);
        guest::number(&id).map_err(|_| ProviderError::Unexpected)?;
        let mut form = vec![
            ("newid", id.as_str()),
            ("name", order.name.as_str()),
            ("full", "1"),
            ("description", "Made by Anima."),
        ];
        if node != template.node {
            form.push(("target", node));
        }
        let path = format!("{}/clone", template.path()?);
        let task = self.api.task(crate::Method::Post, &path, &form).await?;
        Ok(Started {
            follow: Stage::Clone { task, size }.text()?,
            id,
        })
    }

    async fn follow(&self, id: &str, follow: &str) -> Result<Followed, ProviderError> {
        self.step(id, Stage::read(follow)?).await
    }

    async fn install(&self, id: &str, script: &Zeroizing<String>) -> Result<(), ProviderError> {
        self.start_install(id, script).await
    }

    async fn delete(&self, id: &str) -> Result<(), ProviderError> {
        match self.guest(id).await? {
            None => Ok(()),
            Some(guest) => self.destroy(&guest).await,
        }
    }
}
