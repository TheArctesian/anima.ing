//! What other domains add to `Device` and `Query.devices` (API-005, WEB-001, WEB-002, MET-004,
//! MET-006, MET-018, MET-032, R-122, USE-004).

mod interfaces;
mod listing;
mod loaders;
mod metrics;
mod priming;
mod ranking;
mod work;

pub use self::interfaces::{
    SuggestionsOf, WebInterfacesOf, web_interface_suggestions_loader, web_interfaces_loader,
};
pub use self::loaders::{ChecksOf, ResolvedIpOf, StatusOf, UptimeOf};
pub use self::metrics::{
    BatteriesOf, DaemonBuildOf, DaemonNeedOf, DaemonVersionOf, GpusOf, ReadingsOf, StaleOf,
    batteries_loader, daemon_build_loader, daemon_need_loader, daemon_version_loader, gpus_loader,
    readings_loader, stale_loader,
};
pub use self::work::{WorkOf, work_loader};
pub(super) use self::{
    listing::list,
    ranking::{Position, decode as decode_cursor},
};

use super::super::{DevicesById, DevicesBySite, SitesById};
use super::{CredentialStored, RdpCredentialStored, VncCredentialStored};
use async_graphql::dataloader::DataLoader;
use sqlx::PgPool;
/// The loader behind `Device.site`: one query per batch of site ids. It has no cache, so one
/// instance serves every request.
#[must_use]
pub fn site_loader(pool: PgPool) -> DataLoader<SitesById> {
    DataLoader::new(SitesById(pool), tokio::spawn)
}

/// The loader behind `Site.devices`: one query per batch of site ids, no cache.
#[must_use]
pub fn devices_by_site_loader(pool: PgPool) -> DataLoader<DevicesBySite> {
    DataLoader::new(DevicesBySite(pool), tokio::spawn)
}

/// The loader behind `SshSettings.credentialStored`: one query per batch of device ids, no
/// cache, so a secret stored or cleared shows in the next request.
#[must_use]
pub fn credential_loader(pool: PgPool) -> DataLoader<CredentialStored> {
    DataLoader::new(CredentialStored(pool), tokio::spawn)
}

/// The loader behind `RdpSettings.credentialStored`: one query per batch of device ids, no
/// cache.
#[must_use]
pub fn rdp_credential_loader(pool: PgPool) -> DataLoader<RdpCredentialStored> {
    DataLoader::new(RdpCredentialStored(pool), tokio::spawn)
}

/// The loader behind `VncSettings.credentialStored`: one query per batch of device ids, no
/// cache.
#[must_use]
pub fn vnc_credential_loader(pool: PgPool) -> DataLoader<VncCredentialStored> {
    DataLoader::new(VncCredentialStored(pool), tokio::spawn)
}

/// The loader behind `Site.wakeRelay`: one query per batch of device ids, no cache.
#[must_use]
pub fn device_loader(pool: PgPool) -> DataLoader<DevicesById> {
    DataLoader::new(DevicesById(pool), tokio::spawn)
}
