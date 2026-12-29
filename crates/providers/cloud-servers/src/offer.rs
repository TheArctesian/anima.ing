//! What an account can make now, as its provider says.

/// Everything that a form or an agent picks from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offer {
    /// The ISO code of the prices.
    pub currency: String,
    pub locations: Vec<Location>,
    pub types: Vec<ServerType>,
    pub images: Vec<Image>,
    pub ssh_keys: Vec<SshKey>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    pub id: String,
    pub name: String,
}

/// A type with the locations where it can be made now. `x86_64` only: the programs of Anima for
/// Linux are `x86_64` (HM-T33).
#[derive(Clone, Debug, PartialEq)]
pub struct ServerType {
    pub id: String,
    pub name: String,
    pub cores: u32,
    pub memory_mb: u32,
    /// 0 when the disk is not a part of the type.
    pub disk_gb: u32,
    pub prices: Vec<Price>,
}

/// The price in one location, before tax. `None` when the provider does not say it.
#[derive(Clone, Debug, PartialEq)]
pub struct Price {
    pub location: String,
    pub hourly: Option<f64>,
    pub monthly: Option<f64>,
}

/// A stock image of Ubuntu or Debian, or a template of the person (Proxmox).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub id: String,
    pub name: String,
    /// The one location that has it; `None` for each.
    pub location: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshKey {
    pub id: String,
    pub name: String,
}
