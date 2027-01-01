//! What an API key may do beyond its scope: a named permission that only a person who is signed
//! in can grant, and only to a key with the scope `write` (R-335, task L1-5b, D-23).
//!
//! Pure: no database, no request.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::Enum;

/// K1 `KeyPermission`. A key has none unless its operator gave it one when making the key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "KeyPermission")]
pub enum Permission {
    /// Set the device policy of a device: `setDevicePolicy` (CAP-010).
    DevicePolicy,
    /// May hold a test device lease (R-724). Grant with a login or browser token.
    DeviceLease,
    /// Prepare and follow this key's own Hosting requests (H65).
    HostingRequest,
    /// Prepare and follow this key's own private pending-route requests (H109).
    HostingRouteRequest,
    /// Prepare and read a scoped Hosting domain connection request (H115).
    HostingDomainRequest,
    /// Prepare and follow this key's own route removal requests (H113).
    HostingRouteRemovalRequest,
    /// Read scoped history for verified application installations (H82).
    ApplicationHistory,
    /// Prepare and follow this key's own Catalogue override requests (H75).
    CatalogueOverrideRequest,
    /// Read the recorded configuration of exact granted installations (H89).
    ApplicationConfiguration,
    /// Read and prepare threshold alerts for the key's one exact disposable device (H125).
    DeviceThresholdRequest,
    /// List, create and delete servers in the connected cloud accounts (CVM-030). It costs money.
    CloudServers,
    /// Read the domains and records of the connected DNS accounts and prepare exact changes. It
    /// never approves one (HOST-076).
    Dns,
}

/// The root fields that an API key may select only when it holds the permission. Any other key
/// is refused them as it is refused the roots of `API_KEY_REFUSED_ROOTS` (D-23).
const GATED_ROOTS: &[(&str, Permission)] = &[
    ("setDevicePolicy", Permission::DevicePolicy),
    ("hostingCapabilities", Permission::HostingRequest),
    ("prepareHostingRequest", Permission::HostingRequest),
    ("hostingRequest", Permission::HostingRequest),
    (
        "prepareHostingRouteRequest",
        Permission::HostingRouteRequest,
    ),
    ("hostingRouteRequest", Permission::HostingRouteRequest),
    ("prepareHostingRouteCheck", Permission::HostingRouteRequest),
    ("hostingRouteCheckRequest", Permission::HostingRouteRequest),
    (
        "prepareHostingDomainConnection",
        Permission::HostingDomainRequest,
    ),
    ("hostingDomainZones", Permission::HostingDomainRequest),
    ("hostingDomainStatus", Permission::HostingDomainRequest),
    (
        "prepareHostingDomainIngress",
        Permission::HostingDomainRequest,
    ),
    ("hostingDomainIngress", Permission::HostingDomainRequest),
    (
        "hostingDomainWildcardPreview",
        Permission::HostingDomainRequest,
    ),
    (
        "hostingRouteRemovalCapability",
        Permission::HostingRouteRemovalRequest,
    ),
    (
        "hostingRouteRemovalRequest",
        Permission::HostingRouteRemovalRequest,
    ),
    (
        "prepareHostingRouteRemoval",
        Permission::HostingRouteRemovalRequest,
    ),
    ("hostingApplyRecovery", Permission::HostingRequest),
    ("applicationHistorySummary", Permission::ApplicationHistory),
    (
        "catalogueOverridePlan",
        Permission::CatalogueOverrideRequest,
    ),
    (
        "prepareCatalogueOverride",
        Permission::CatalogueOverrideRequest,
    ),
    (
        "catalogueOverrideRequest",
        Permission::CatalogueOverrideRequest,
    ),
    (
        "managedApplicationConfig",
        Permission::ApplicationConfiguration,
    ),
    ("deviceThresholdAlerts", Permission::DeviceThresholdRequest),
    ("deviceThresholdChange", Permission::DeviceThresholdRequest),
    (
        "prepareDeviceThresholdChange",
        Permission::DeviceThresholdRequest,
    ),
    ("cloudAccounts", Permission::CloudServers),
    ("cloudAccountOptions", Permission::CloudServers),
    ("cloudServers", Permission::CloudServers),
    ("cloudFoundServers", Permission::CloudServers),
    ("createCloudServer", Permission::CloudServers),
    ("deleteCloudServer", Permission::CloudServers),
    ("cloudServersPlan", Permission::CloudServers),
    ("cloudServersOrder", Permission::CloudServers),
    ("createCloudServers", Permission::CloudServers),
    ("retryCloudServers", Permission::CloudServers),
    ("dnsAccounts", Permission::Dns),
    ("dnsDomains", Permission::Dns),
    ("dnsRecords", Permission::Dns),
    ("dnsChanges", Permission::Dns),
    ("dnsChange", Permission::Dns),
    ("prepareDnsChange", Permission::Dns),
];

impl Permission {
    /// The text stored in `api_tokens.permissions` and written in the audit entry: the K1 name.
    pub(in crate::fleet::access) const fn as_str(self) -> &'static str {
        match self {
            Self::DevicePolicy => "DEVICE_POLICY",
            Self::DeviceLease => "DEVICE_LEASE",
            Self::HostingRequest => "HOSTING_REQUEST",
            Self::HostingRouteRequest => "HOSTING_ROUTE_REQUEST",
            Self::HostingDomainRequest => "HOSTING_DOMAIN_REQUEST",
            Self::HostingRouteRemovalRequest => "HOSTING_ROUTE_REMOVAL_REQUEST",
            Self::ApplicationHistory => "APPLICATION_HISTORY",
            Self::CatalogueOverrideRequest => "CATALOGUE_OVERRIDE_REQUEST",
            Self::ApplicationConfiguration => "APPLICATION_CONFIGURATION",
            Self::DeviceThresholdRequest => "DEVICE_THRESHOLD_REQUEST",
            Self::CloudServers => "CLOUD_SERVERS",
            Self::Dns => "DNS",
        }
    }

    /// The permission stored as `text`; `None` for anything else.
    pub(in crate::fleet::access) fn from_stored(text: &str) -> Option<Self> {
        match text {
            "DEVICE_POLICY" => Some(Self::DevicePolicy),
            "DEVICE_LEASE" => Some(Self::DeviceLease),
            "HOSTING_REQUEST" => Some(Self::HostingRequest),
            "HOSTING_ROUTE_REQUEST" => Some(Self::HostingRouteRequest),
            "HOSTING_DOMAIN_REQUEST" => Some(Self::HostingDomainRequest),
            "HOSTING_ROUTE_REMOVAL_REQUEST" => Some(Self::HostingRouteRemovalRequest),
            "APPLICATION_HISTORY" => Some(Self::ApplicationHistory),
            "CATALOGUE_OVERRIDE_REQUEST" => Some(Self::CatalogueOverrideRequest),
            "APPLICATION_CONFIGURATION" => Some(Self::ApplicationConfiguration),
            "DEVICE_THRESHOLD_REQUEST" => Some(Self::DeviceThresholdRequest),
            "CLOUD_SERVERS" => Some(Self::CloudServers),
            "DNS" => Some(Self::Dns),
            _ => None,
        }
    }

    /// The permission that the root field `name` needs; `None` for a field with no such rule.
    pub(in crate::fleet::access) fn gating(name: &str) -> Option<Self> {
        GATED_ROOTS
            .iter()
            .find_map(|(root, permission)| (*root == name).then_some(*permission))
    }
}

/// The permissions in `wanted` once each, in the order of their first mention.
pub(in crate::fleet::access) fn distinct(wanted: &[Permission]) -> Vec<Permission> {
    let mut kept = Vec::with_capacity(wanted.len());
    for permission in wanted {
        if !kept.contains(permission) {
            kept.push(*permission);
        }
    }
    kept
}
