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
pub use field::{Choice, Credentials, Field, FieldFault, Setup};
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

    /// The key, the name and the form.
    const fn about(self) -> (&'static str, &'static str, &'static [Field]) {
        match self {
            Self::Hetzner => ("hetzner", "Hetzner Cloud", hetzner::FIELDS),
            Self::DigitalOcean => ("digitalocean", "DigitalOcean", digitalocean::FIELDS),
            Self::Vultr => ("vultr", "Vultr", vultr::FIELDS),
            Self::Aws => ("aws", "AWS", aws::FIELDS),
            Self::Azure => ("azure", "Microsoft Azure", azure::FIELDS),
            Self::Google => ("google", "Google Cloud", google::FIELDS),
            Self::Ovhcloud => ("ovhcloud", "OVHcloud", ovhcloud::FIELDS),
            Self::Proxmox => ("proxmox", "Proxmox VE", proxmox::FIELDS),
        }
    }

    /// The key that is stored and that the hub API takes.
    #[must_use]
    pub const fn key(self) -> &'static str {
        self.about().0
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        self.about().1
    }

    /// What a person types to connect an account.
    #[must_use]
    pub const fn fields(self) -> &'static [Field] {
        self.about().2
    }

    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|provider| provider.key() == key)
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
