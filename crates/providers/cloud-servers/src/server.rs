//! A server to make, and a server that a provider has.

use zeroize::Zeroizing;

/// A server to make. The caller checks the name: 1 to 63 small letters, digits and hyphens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub name: String,
    pub location: String,
    /// Empty for a provider that is sized by hand.
    pub server_type: String,
    pub image: String,
    /// Identifiers from [`crate::Offer::ssh_keys`].
    pub ssh_keys: Vec<String>,
    /// Only for a provider that is sized by hand.
    pub size: Option<Size>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub cores: u32,
    pub memory_mb: u32,
    pub disk_gb: u32,
}

/// The install of Anima at the first boot. It holds a one-use code, so it has no `Debug`.
pub struct FirstBoot {
    /// A `#cloud-config`, for a provider that takes user data.
    pub user_data: Zeroizing<String>,
}

/// A server that the provider started to make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Started {
    pub id: String,
    /// What [`crate::ServerAccount::follow`] takes next. Holds no secret: the hub stores it.
    pub follow: String,
}

/// How far a new server is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Followed {
    /// Ask again with this text.
    Wait(String),
    /// It runs and installs Anima by itself.
    Running,
    /// It runs, and [`crate::ServerAccount::install`] must now start the install in it.
    WantsInstall,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServerState {
    /// It is being made or started.
    Starting,
    Running,
    Off,
    /// It is being deleted, or the provider reports a fault.
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Server {
    pub id: String,
    pub name: String,
    pub state: ServerState,
    pub location: String,
    /// The type, or the size for a provider that is sized by hand.
    pub server_type: String,
    /// The public IPv4 address, when it has one.
    pub address: Option<String>,
}
