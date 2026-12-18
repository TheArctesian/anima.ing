//! The devices GraphQL part (K1; API-003, API-005, API-006, VPN-002, DEV-010, DEV-015, R-011).

mod connection;
mod credential;
mod credential_input;
mod device;
pub(super) mod error;
mod filter;
mod input;
mod remote;
pub mod screen_sharing;
mod site;
mod ssh;
mod standing;
pub(super) mod trail;

use std::sync::Arc;

use async_graphql::{Context, ID, Object, Result, dataloader::DataLoader};
use sqlx::PgPool;
use uuid::Uuid;

pub use self::{
    credential_input::{PasswordCredential, SshCredential},
    input::SshSettingsInput,
    remote::{
        RdpCredentialStored, RdpSettingsInput, TransferPolicyInput, VncCredentialStored,
        VncSettingsInput,
    },
    ssh::CredentialStored,
    standing::{
        BatteriesOf, ChecksOf, DaemonBuildOf, DaemonNeedOf, DaemonVersionOf, GpusOf, ReadingsOf,
        ResolvedIpOf, StaleOf, StatusOf, SuggestionsOf, UptimeOf, WebInterfacesOf,
        batteries_loader, credential_loader, daemon_build_loader, daemon_need_loader,
        daemon_version_loader, device_loader, devices_by_site_loader, gpus_loader,
        rdp_credential_loader, readings_loader, site_loader, stale_loader, vnc_credential_loader,
        web_interface_suggestions_loader, web_interfaces_loader, work_loader,
    },
};
pub(crate) use input::device_id;

use self::{
    connection::{DEFAULT_FIRST, DeviceConnection},
    error::to_graphql,
    filter::{DeviceFilterInput, DeviceSort, list_args},
    input::{CreateDeviceInput, UpdateDeviceInput, checked},
    remote::{DeviceRdp, DeviceVnc, clear_password, set_password, set_wake_relay},
    ssh::DeviceSsh,
};
use super::{
    Error, FieldError, hub_device, map,
    model::{Device, NewSiteInput, Site},
    rules::{validate_change, validate_new_device, validate_new_site},
    store,
};
use crate::{
    api_errors::{begin, commit, internal, invalid, pool},
    clock::Clock,
    fleet::{access::Authenticated, checks, credentials::PasswordKind, events::Trail},
    ids::{DeviceId, SiteId},
    scalars::Cidr,
};

pub(crate) use credential::stage_removal;

/// The loader behind `Device.status`: one `checks::statuses` call per batch, judged at the
/// schema clock's time read once per batch (CHK-004). No cache.
#[must_use]
pub fn status_loader(pool: PgPool, clock: Arc<dyn Clock>) -> DataLoader<StatusOf> {
    DataLoader::new(StatusOf { db: pool, clock }, tokio::spawn)
}

/// The loader behind `Device.uptime`: one `checks::uptimes` call per window per batch. No cache.
#[must_use]
pub fn uptime_loader(pool: PgPool, clock: Arc<dyn Clock>) -> DataLoader<UptimeOf> {
    DataLoader::new(UptimeOf { db: pool, clock }, tokio::spawn)
}

/// The loader behind `Device.checks`: one query per batch of device ids, no cache.
#[must_use]
pub fn checks_loader(pool: PgPool) -> DataLoader<ChecksOf> {
    DataLoader::new(ChecksOf(pool), tokio::spawn)
}

/// The loader behind `Device.ip` for a device whose host is a name: one query per batch, no
/// cache.
#[must_use]
pub fn resolved_ip_loader(pool: PgPool) -> DataLoader<ResolvedIpOf> {
    DataLoader::new(ResolvedIpOf(pool), tokio::spawn)
}

#[derive(Default)]
pub struct Query;

/// Merged into the root `Query` (`schema.rs`); the name only keeps it apart from the others.
#[Object(name = "DevicesQuery")]
impl Query {
    #[graphql(guard = "Authenticated")]
    async fn device_map(&self, ctx: &Context<'_>) -> Result<Vec<map::DeviceMapEntry>> {
        crate::fleet::access::person_only(ctx)?;
        map::read(ctx).await
    }

    #[graphql(guard = "Authenticated")]
    async fn sites(&self, ctx: &Context<'_>) -> Result<Vec<Site>> {
        store::list_sites(pool(ctx)?).await.map_err(to_graphql)
    }

    #[graphql(guard = "Authenticated")]
    async fn device(&self, ctx: &Context<'_>, id: ID) -> Result<Option<Device>> {
        let id = id
            .parse()
            .map_err(|_| invalid(&[FieldError::new("id", "That device id is not valid.")]))?;
        match store::get(pool(ctx)?, id).await {
            Ok(device) => Ok(Some(device)),
            Err(Error::NotFound(_)) => Ok(None),
            Err(error) => Err(to_graphql(error)),
        }
    }

    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "K1 fixes the argument list of Query.devices"
    )]
    async fn devices(
        &self,
        ctx: &Context<'_>,
        filter: Option<DeviceFilterInput>,
        #[graphql(default_with = "Some(DeviceSort::Name)")] sort: Option<DeviceSort>,
        #[graphql(default_with = "Some(DEFAULT_FIRST)")] first: Option<i32>,
        after: Option<String>,
    ) -> Result<DeviceConnection> {
        let sort = sort.unwrap_or_default();
        let args = list_args(
            sort,
            first.unwrap_or(DEFAULT_FIRST),
            after.as_deref(),
            filter,
        )
        .map_err(|e| invalid(&e))?;
        standing::list(ctx, sort, args).await
    }

    #[graphql(guard = "Authenticated")]
    async fn tags(&self, ctx: &Context<'_>) -> Result<Vec<String>> {
        store::tags(pool(ctx)?).await.map_err(to_graphql)
    }
}

/// Each mutation validates, then writes its change, one event and one audit entry in one
/// transaction: if any step fails, nothing is stored.
#[derive(Default)]
pub struct Mutation;

/// Merged into the root `Mutation`.
#[Object(name = "DevicesMutation")]
impl Mutation {
    #[graphql(guard = "Authenticated")]
    async fn clear_device_pins(&self, ctx: &Context<'_>, device_ids: Vec<ID>) -> Result<bool> {
        crate::fleet::access::person_only(ctx)?;
        map::clear(ctx, device_ids).await
    }

    #[graphql(guard = "Authenticated")]
    async fn set_device_placement(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
        input: Option<map::DevicePlacementInput>,
    ) -> Result<bool> {
        crate::fleet::access::person_only(ctx)?;
        map::place(ctx, device_id, input).await
    }

    #[graphql(guard = "Authenticated")]
    async fn set_storage_folders(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
        folder_ids: Option<Vec<String>>,
    ) -> Result<bool> {
        crate::fleet::access::person_only(ctx)?;
        super::folders::edit(ctx, device_id, folder_ids, |id, key| {
            ctx.data_opt::<crate::fleet::metrics::Feed>()?
                .folder_path(id, key)
        })
        .await
    }

    #[graphql(guard = "Authenticated")]
    async fn set_device_group(
        &self,
        ctx: &Context<'_>,
        device_ids: Vec<ID>,
        name: Option<String>,
    ) -> Result<bool> {
        crate::fleet::access::person_only(ctx)?;
        map::edit(ctx, device_ids, name).await
    }

    #[graphql(guard = "Authenticated")]
    async fn create_site(&self, ctx: &Context<'_>, name: String, subnet: Cidr) -> Result<Site> {
        let new = checked(validate_new_site(&NewSiteInput { name, subnet }), None)?;
        let trail = Trail::from_context(ctx)?;
        let id = SiteId::from(Uuid::now_v7());
        let mut tx = begin(ctx).await?;
        let site = store::create_site(&mut tx, id, &new)
            .await
            .map_err(to_graphql)?;
        trail
            .write(&mut tx, trail::site_added(&site))
            .await
            .map_err(internal)?;
        commit(tx).await?;
        Ok(site)
    }

    #[graphql(guard = "Authenticated")]
    async fn create_device(&self, ctx: &Context<'_>, input: CreateDeviceInput) -> Result<Device> {
        let add_default_check = input.add_default_check();
        let (form, bad_site) = input.into_form();
        let new = checked(validate_new_device(&form), bad_site)?;
        hub_device::refuse_new(&new.kind).map_err(|refusal| invalid(&[refusal]))?;
        let trail = Trail::from_context(ctx)?;
        let id = DeviceId::from(Uuid::now_v7());
        let mut tx = begin(ctx).await?;
        let device = store::create_device(&mut tx, id, trail.now, &new)
            .await
            .map_err(to_graphql)?;
        if add_default_check {
            checks::add_default_check(&mut tx, id)
                .await
                .map_err(internal)?;
        }
        trail
            .write(
                &mut tx,
                trail::device_added(&device, &new, add_default_check),
            )
            .await
            .map_err(internal)?;
        commit(tx).await?;
        Ok(device)
    }

    #[graphql(guard = "Authenticated")]
    async fn update_device(
        &self,
        ctx: &Context<'_>,
        id: ID,
        input: UpdateDeviceInput,
    ) -> Result<Device> {
        let (form, bad_site) = input.into_form();
        let id = device_id(&id);
        let bad_ids: Vec<_> = id
            .as_ref()
            .err()
            .cloned()
            .into_iter()
            .chain(bad_site)
            .collect();
        let change = checked(validate_change(&form), bad_ids)?;
        let id = id.map_err(|error| invalid(&[error]))?;
        if change.is_empty() {
            return store::get(pool(ctx)?, id).await.map_err(to_graphql);
        }
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        hub_device::check_change(&mut *tx, id, &change)
            .await
            .map_err(to_graphql)?;
        let device = store::update_device(&mut tx, id, trail.now, &change)
            .await
            .map_err(to_graphql)?;
        trail
            .write(&mut tx, trail::device_updated(&device, &change))
            .await
            .map_err(internal)?;
        commit(tx).await?;
        Ok(device)
    }

    /// Seals and stores the device's SSH secret, replacing any earlier one (DEV-012, SEC-003).
    #[graphql(guard = "Authenticated")]
    async fn set_ssh_credential(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
        credential: SshCredential,
    ) -> Result<DeviceSsh> {
        credential::set(ctx, &device_id, credential).await
    }

    /// Deletes the device's SSH secret.
    #[graphql(guard = "Authenticated")]
    async fn clear_ssh_credential(&self, ctx: &Context<'_>, device_id: ID) -> Result<DeviceSsh> {
        credential::clear(ctx, &device_id).await
    }

    /// Sets or, with a null `deviceId`, clears the device that wakes the site's devices (D-7).
    #[graphql(guard = "Authenticated")]
    async fn set_site_wake_relay(
        &self,
        ctx: &Context<'_>,
        site_id: ID,
        device_id: Option<ID>,
    ) -> Result<Site> {
        set_wake_relay(ctx, &site_id, device_id.as_ref()).await
    }

    /// Seals and stores the device's RDP password, replacing any earlier one (DEV-011, SEC-003).
    #[graphql(guard = "Authenticated")]
    async fn set_rdp_credential(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
        credential: PasswordCredential,
    ) -> Result<DeviceRdp> {
        let device = set_password(ctx, &device_id, credential, PasswordKind::Rdp).await?;
        Ok(DeviceRdp::new(&device, Some(true)))
    }

    /// Deletes the device's RDP password.
    #[graphql(guard = "Authenticated")]
    async fn clear_rdp_credential(&self, ctx: &Context<'_>, device_id: ID) -> Result<DeviceRdp> {
        let device = clear_password(ctx, &device_id, PasswordKind::Rdp).await?;
        Ok(DeviceRdp::new(&device, Some(false)))
    }

    /// Seals and stores the device's VNC password, replacing any earlier one (DEV-011, SEC-003).
    #[graphql(guard = "Authenticated")]
    async fn set_vnc_credential(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
        credential: PasswordCredential,
    ) -> Result<DeviceVnc> {
        let device = set_password(ctx, &device_id, credential, PasswordKind::Vnc).await?;
        Ok(DeviceVnc::new(&device, Some(true)))
    }

    /// Deletes the device's VNC password.
    #[graphql(guard = "Authenticated")]
    async fn clear_vnc_credential(&self, ctx: &Context<'_>, device_id: ID) -> Result<DeviceVnc> {
        let device = clear_password(ctx, &device_id, PasswordKind::Vnc).await?;
        Ok(DeviceVnc::new(&device, Some(false)))
    }
}
