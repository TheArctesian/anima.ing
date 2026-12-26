//! Servers in a person's own account at a cloud provider (CVM-030): what each provider asks to
//! connect an account, what it sells, and how a server is made, followed and deleted.
//!
//! No network, no clock, no database and no log here: a [`Caller`] of the hub sends each request.
//! A credential is in a header or a body of a [`Call`] and in nothing else (LOG-007).

mod account;
mod aws;
mod azure;
mod call;
mod digitalocean;
mod error;
mod field;
mod google;
mod hetzner;
mod offer;
mod ovhcloud;
mod proxmox;
mod rest;
mod server;
mod token;
mod vultr;

pub use account::{Connected, ServerAccount, open};
pub use call::{Answer, Call, Caller, Method, Unreachable};
pub use error::ProviderError;
pub use field::{Choice, Credentials, Field, FieldFault};
pub use offer::{Image, Location, Offer, Price, ServerType, SshKey};
pub use server::{FirstBoot, Followed, Order, Server, ServerState, Size, Started};

/// A provider that a person can connect (CVM-030): the providers of `ServerOS` Panel 2026.12.21,
/// Microsoft Azure and Google Cloud.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Provider {
    Hetzner,
    DigitalOcean,
    Vultr,
    Aws,
    Azure,
    Google,
    Ovhcloud,
    Proxmox,
}

impl Provider {
    pub const ALL: [Self; 8] = [
        Self::Hetzner,
        Self::DigitalOcean,
        Self::Vultr,
        Self::Aws,
        Self::Azure,
        Self::Google,
        Self::Ovhcloud,
        Self::Proxmox,
    ];

    /// The key that is stored and that the hub API takes.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Hetzner => "hetzner",
            Self::DigitalOcean => "digitalocean",
            Self::Vultr => "vultr",
            Self::Aws => "aws",
            Self::Azure => "azure",
            Self::Google => "google",
            Self::Ovhcloud => "ovhcloud",
            Self::Proxmox => "proxmox",
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Hetzner => "Hetzner Cloud",
            Self::DigitalOcean => "DigitalOcean",
            Self::Vultr => "Vultr",
            Self::Aws => "AWS",
            Self::Azure => "Microsoft Azure",
            Self::Google => "Google Cloud",
            Self::Ovhcloud => "OVHcloud",
            Self::Proxmox => "Proxmox VE",
        }
    }

    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|provider| provider.key() == key)
    }

    /// What a person types to connect an account.
    #[must_use]
    pub const fn fields(self) -> &'static [Field] {
        match self {
            Self::Hetzner => hetzner::FIELDS,
            Self::DigitalOcean => digitalocean::FIELDS,
            Self::Vultr => vultr::FIELDS,
            Self::Aws => aws::FIELDS,
            Self::Azure => azure::FIELDS,
            Self::Google => google::FIELDS,
            Self::Ovhcloud => ovhcloud::FIELDS,
            Self::Proxmox => proxmox::FIELDS,
        }
    }

    /// Whether the person picks cores, memory and disk by hand and not a type.
    #[must_use]
    pub const fn sized_by_hand(self) -> bool {
        matches!(self, Self::Proxmox)
    }

    /// Whether the install runs in the server after it started ([`Followed::WantsInstall`]) and
    /// not from its user data.
    #[must_use]
    pub const fn installs_after_start(self) -> bool {
        matches!(self, Self::Proxmox)
    }
}

#[cfg(test)]
mod tests;
