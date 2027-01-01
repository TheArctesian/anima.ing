//! MCP-002, MCP-003.

use serde::{Deserialize, Serialize};

/// A group of tools for one operator noun (`--toolsets`, MCP-002).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum ToolSet {
    Devices,
    Checks,
    Maintenance,
    Events,
    Sessions,
    Notifications,
    Web,
    Models,
    Releases,
    Vpn,
    Retention,
    Link,
    Extensions,
    Sources,
    Projects,
    Repositories,
    Timeline,
    Records,
    Agents,
    Bots,
    Billing,
    Cloud,
}

/// What a tool needs from the token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Reads only.
    Read,
    /// Changes something; a read-scope key gets FORBIDDEN from the hub.
    Write,
    /// Changes something an API key may never do (INT-003, "L" in the plan's table); listed
    /// only for a login token (MCP-003).
    Login,
    /// Changes something an API key may do only when it holds this permission (R-335, task
    /// L1-5b). Listed for a login token and for such a key.
    Permitted(KeyPermission),
    /// Reads allowed only for a signed-in operator or a key holding this permission.
    PermittedRead(KeyPermission),
    /// Reads offered only to an API key holding this permission.
    KeyRead(KeyPermission),
}

/// K1 `KeyPermission`: what an API key may hold beyond its scope (R-335).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyPermission {
    /// `setDevicePolicy` (CAP-010).
    DevicePolicy,
    /// Holding a test device lease (R-724).
    DeviceLease,
    /// Preparing and reading scoped Hosting requests (H65).
    HostingRequest,
    /// Preparing and reading scoped private route requests (H109).
    HostingRouteRequest,
    /// Prepare and read scoped domain connection requests (H115).
    HostingDomainRequest,
    /// Preparing and reading scoped route removal requests (H113).
    HostingRouteRemovalRequest,
    /// Scoped work history for verified managed application bindings (H82).
    ApplicationHistory,
    /// Prepare and follow an exact Catalogue override (H75).
    CatalogueOverrideRequest,
    /// Recorded declarations for exact managed installations (H89).
    ApplicationConfiguration,
    DeviceThresholdRequest,
    /// Listing, creating and deleting servers in the connected cloud accounts (CVM-030).
    CloudServers,
    /// Reading the domains of the connected DNS accounts and preparing changes (HOST-076).
    Dns,
}

/// Whether a tool reads or changes things; each kind has its own default state (MCP-002).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Read,
    Change,
}

impl Access {
    #[must_use]
    pub const fn kind(self) -> Kind {
        match self {
            Self::Read | Self::PermittedRead(_) | Self::KeyRead(_) => Kind::Read,
            Self::Write | Self::Login | Self::Permitted(_) => Kind::Change,
        }
    }

    /// Whether an API key may call the tool only with the operator's own sign-in or, for a tool
    /// with a permission, only when it holds the permission (INT-003, R-335).
    #[must_use]
    pub const fn needs_sign_in(self) -> bool {
        matches!(
            self,
            Self::Login | Self::Permitted(_) | Self::PermittedRead(_) | Self::KeyRead(_)
        )
    }

    /// Whether an API key that holds `held` may call the tool.
    #[must_use]
    pub fn open_to_key(self, held: &[KeyPermission]) -> bool {
        match self {
            Self::Read | Self::Write => true,
            Self::Login => false,
            Self::Permitted(needed) | Self::PermittedRead(needed) | Self::KeyRead(needed) => {
                held.contains(&needed)
            }
        }
    }

    #[must_use]
    pub const fn requires_key(self) -> bool {
        matches!(self, Self::KeyRead(_))
    }
}

impl Kind {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Change => "change",
        }
    }
}

impl ToolSet {
    pub const ALL: [Self; 22] = [
        Self::Devices,
        Self::Checks,
        Self::Maintenance,
        Self::Events,
        Self::Sessions,
        Self::Notifications,
        Self::Web,
        Self::Models,
        Self::Releases,
        Self::Vpn,
        Self::Retention,
        Self::Link,
        Self::Extensions,
        Self::Sources,
        Self::Projects,
        Self::Repositories,
        Self::Timeline,
        Self::Records,
        Self::Agents,
        Self::Bots,
        Self::Billing,
        Self::Cloud,
    ];

    /// The set's name as `--toolsets` takes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Devices => "devices",
            Self::Checks => "checks",
            Self::Maintenance => "maintenance",
            Self::Events => "events",
            Self::Sessions => "sessions",
            Self::Notifications => "notifications",
            Self::Web => "web",
            Self::Models => "models",
            Self::Releases => "releases",
            Self::Vpn => "vpn",
            Self::Retention => "retention",
            Self::Link => "link",
            Self::Extensions => "extensions",
            Self::Sources => "sources",
            Self::Projects => "projects",
            Self::Repositories => "repositories",
            Self::Timeline => "timeline",
            Self::Records => "records",
            Self::Agents => "agents",
            Self::Bots => "bots",
            Self::Billing => "billing",
            Self::Cloud => "cloud",
        }
    }

    /// The set named `name`, as [`ToolSet::name`] writes it.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|set| set.name() == name)
    }
}

/// `names` joined with commas; `none` when empty.
#[must_use]
pub fn joined<S: AsRef<str>>(names: &[S]) -> String {
    if names.is_empty() {
        return "none".to_owned();
    }
    names
        .iter()
        .map(AsRef::as_ref)
        .collect::<Vec<_>>()
        .join(", ")
}

/// `sets` by name, joined with commas; `none` when empty.
#[must_use]
pub fn names(sets: &[ToolSet]) -> String {
    joined(&sets.iter().map(|set| set.name()).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_002_sets_have_names_both_ways() {
        for set in ToolSet::ALL {
            assert_eq!(ToolSet::named(set.name()), Some(set));
        }
        assert_eq!(names(&[ToolSet::Devices, ToolSet::Vpn]), "devices, vpn");
        assert_eq!(names(&[]), "none");
    }
}
