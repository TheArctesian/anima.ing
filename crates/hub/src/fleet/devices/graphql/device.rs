//! `Device` (K1), with the fields that join the checks domain (R-011) and remote access
//! (RA-020, RA-030..033).

use std::sync::Arc;

use async_graphql::{Context, ID, Object, Result, dataloader::DataLoader};
use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::{
    error::to_graphql,
    keep_awake::DeviceKeepAwake,
    remote::{DeviceRdp, DeviceVnc},
    screen_sharing::ScreenSharingSetupOf,
    ssh::DeviceSsh,
    standing::{
        BatteriesOf, ChecksOf, DaemonBuildOf, DaemonNeedOf, DaemonVersionOf, GpusOf, ReadingsOf,
        ResolvedIpOf, StaleOf, StatusOf, SuggestionsOf, UptimeOf, WebInterfacesOf, WorkOf,
    },
};
use crate::{
    api_errors::{internal, schema_dependency},
    clock::Clock,
    fleet::{
        checks::{
            Check, UptimeWindow,
            graphql::{RecentBeat, recent_beats},
        },
        devices::{
            DeviceWork, Distribution, Error, MacAddressSource, MetricsSource, Missing,
            OperatingSystem, QualityPreset, ScreenSharingSetup, SitesById, TransferPolicy,
            model::{Device, Site},
            warnings::{AccessWarning, access_warnings},
        },
        machine_checks,
        metrics::{self, Battery, DaemonNeed, Gpu, MetricRange, MetricSeries, Readings, Storage},
        os_updates, rollout,
        trust::graphql::{ServerCertificatesByDevice, VncCertificateKey},
        web_interfaces::{Suggestion, WebInterface},
    },
    scalars::IpAddr,
    schema::primed,
    status::Status,
};

#[Object]
impl Device {
    async fn id(&self) -> ID {
        ID(self.id.to_string())
    }

    async fn site(&self, ctx: &Context<'_>) -> Result<Site> {
        primed::load_one::<SitesById, _>(ctx, self.site)
            .await?
            .map_err(to_graphql)?
            .ok_or_else(|| to_graphql(Error::NotFound(Missing::Site(self.site))))
    }

    async fn name(&self) -> &str {
        &self.name
    }

    async fn host(&self) -> &str {
        &self.host
    }

    /// The host when it is an IP literal, else the address the last check resolved (R-026(3)).
    async fn ip(&self, ctx: &Context<'_>) -> Result<Option<IpAddr>> {
        if let Some(literal) = self.ip {
            return Ok(Some(IpAddr(literal)));
        }
        let resolved = primed::load_one::<ResolvedIpOf, _>(ctx, self.id)
            .await?
            .map_err(internal)?;
        Ok(resolved.map(IpAddr))
    }

    async fn kind(&self) -> &str {
        &self.kind
    }

    async fn os(&self) -> OperatingSystem {
        self.os
    }

    /// The detected Linux distribution or appliance ID; null until detected or when not Linux (DEV-016).
    async fn distribution(&self) -> Option<&str> {
        if self.os == OperatingSystem::Linux {
            self.distribution.as_ref().map(Distribution::as_str)
        } else {
            None
        }
    }

    async fn tags(&self) -> &[String] {
        &self.tags
    }

    /// Manual maintenance flag (CHK-006).
    async fn maintenance(&self) -> bool {
        self.maintenance
    }

    /// The worst status of the device's checks (CHK-004).
    async fn status(&self, ctx: &Context<'_>) -> Result<Status> {
        let status = primed::load_one::<StatusOf, _>(ctx, self.id)
            .await?
            .map_err(internal)?;
        Ok(status.unwrap_or(Status::Unknown))
    }

    async fn checks(&self, ctx: &Context<'_>) -> Result<Vec<Check>> {
        let checks = primed::load_one::<ChecksOf, _>(ctx, self.id)
            .await?
            .map_err(internal)?;
        Ok(checks.unwrap_or_default())
    }

    /// The newest `first` beats over all the device's checks, newest first: its bar (DEV-030).
    async fn recent_beats(
        &self,
        ctx: &Context<'_>,
        #[graphql(default_with = "Some(50)")] first: Option<i32>,
    ) -> Result<Vec<RecentBeat>> {
        recent_beats(ctx, self.id, first.unwrap_or(50)).await
    }

    /// The device's web interfaces in creation order (WEB-001).
    async fn web_interfaces(&self, ctx: &Context<'_>) -> Result<Vec<WebInterface>> {
        let interfaces = primed::load_one::<WebInterfacesOf, _>(ctx, self.id)
            .await?
            .map_err(internal)?;
        Ok(interfaces.unwrap_or_default())
    }

    /// The device's HTTP checks offered as interfaces (WEB-002).
    async fn web_interface_suggestions(&self, ctx: &Context<'_>) -> Result<Vec<Suggestion>> {
        let suggestions = schema_dependency::<DataLoader<SuggestionsOf>>(ctx)?
            .load_one(self.id)
            .await
            .map_err(internal)?;
        Ok(suggestions.unwrap_or_default())
    }

    /// Uptime ratio 0..1 from the aggregate tables; null with no counted beats (CHK-011).
    async fn uptime(&self, ctx: &Context<'_>, window: UptimeWindow) -> Result<Option<f64>> {
        primed::load_one::<UptimeOf, _>(ctx, (self.id, window))
            .await?
            .map_err(internal)
    }

    /// The current CPU, memory, disk, interface and load readings; null without a sample in
    /// the last 2 minutes (MET-004).
    async fn readings(&self, ctx: &Context<'_>) -> Result<Option<Readings>> {
        primed::load_one::<ReadingsOf, _>(ctx, self.id)
            .await?
            .map_err(internal)
    }

    /// The device's metric series over `range` ending now, points oldest first (MET-003).
    /// It reads one device by design: the detail view, so it needs no loader.
    async fn metrics(&self, ctx: &Context<'_>, range: MetricRange) -> Result<Vec<MetricSeries>> {
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        metrics::series(schema_dependency::<PgPool>(ctx)?, self.id, range, now)
            .await
            .map_err(internal)
    }

    /// The device's storage drive by drive, with the latest use of each mount and the activity
    /// of each drive (MET-026, MET-029). It reads one device by design: the detail view, so it
    /// needs no loader.
    async fn storage(&self, ctx: &Context<'_>) -> Result<Storage> {
        super::storage::storage(ctx, self).await
    }

    async fn storage_directory(
        &self,
        ctx: &Context<'_>,
        parent_id: Option<String>,
        #[graphql(default = 0)] offset: i32,
    ) -> Result<Option<metrics::StorageDirectory>> {
        crate::fleet::access::person_only(ctx)?;
        if self.metrics_source != MetricsSource::Daemon {
            return Ok(None);
        }
        Ok(schema_dependency::<metrics::Feed>(ctx)?
            .browse
            .list(self.id, parent_id, offset)
            .await)
    }

    /// The device's GPUs by index (MET-006).
    async fn gpus(&self, ctx: &Context<'_>) -> Result<Vec<Gpu>> {
        let gpus = schema_dependency::<DataLoader<GpusOf>>(ctx)?
            .load_one(self.id)
            .await
            .map_err(internal)?;
        Ok(gpus.unwrap_or_default())
    }

    /// The batteries that power the device, by name, as its daemon last listed them; empty for
    /// a device with none (MET-032).
    async fn batteries(&self, ctx: &Context<'_>) -> Result<Vec<Battery>> {
        let batteries = primed::load_one::<BatteriesOf, _>(ctx, self.id)
            .await?
            .map_err(internal)?;
        Ok(batteries.unwrap_or_default())
    }

    async fn ssh(&self) -> DeviceSsh {
        DeviceSsh {
            device: self.id,
            settings: self.ssh.clone(),
            credential_stored: None,
        }
    }

    async fn rdp(&self) -> DeviceRdp {
        DeviceRdp::new(self, None)
    }

    async fn vnc(&self) -> DeviceVnc {
        DeviceVnc::new(self, None)
    }

    /// Lower-case `aa:bb:cc:dd:ee:ff` (RA-031).
    /// The last screen-sharing setup the operator asked for; null when never asked (LVS-001).
    async fn screen_sharing_setup(&self, ctx: &Context<'_>) -> Result<Option<ScreenSharingSetup>> {
        schema_dependency::<DataLoader<ScreenSharingSetupOf>>(ctx)?
            .load_one(self.id)
            .await
            .map_err(to_graphql)
    }

    async fn mac_address(&self) -> Option<String> {
        self.mac_address.map(|mac| mac.to_string())
    }

    /// Where `macAddress` came from; null when the device has none (RA-075).
    async fn mac_address_source(&self) -> Option<MacAddressSource> {
        MacAddressSource::of(self.mac_address, self.mac_address_reported)
    }

    async fn metrics_source(&self) -> MetricsSource {
        self.metrics_source
    }

    /// True when the source is DAEMON and the daemon is stale: no batch in the last 30 seconds,
    /// none yet, or its token revoked (MET-018, R-092 D-7).
    async fn metrics_stale(&self, ctx: &Context<'_>) -> Result<bool> {
        if self.metrics_source != MetricsSource::Daemon {
            return Ok(false);
        }
        let stale = schema_dependency::<DataLoader<StaleOf>>(ctx)?
            .load_one(self.id)
            .await
            .map_err(internal)?;
        Ok(stale.unwrap_or(true))
    }

    /// The version of the device's daemon from its last batch, when the source is DAEMON; null
    /// for a daemon older than R-122, one that has not pushed since its token was made, and
    /// any other source (R-122, ROL-051).
    async fn daemon_version(&self, ctx: &Context<'_>) -> Result<Option<String>> {
        if self.metrics_source != MetricsSource::Daemon {
            return Ok(None);
        }
        schema_dependency::<DataLoader<DaemonVersionOf>>(ctx)?
            .load_one(self.id)
            .await
            .map_err(internal)
    }

    /// The build of the device's daemon from its last batch, when the source is DAEMON: a known
    /// version, the commit, the architecture and the updater; null for a daemon older than
    /// R-897, one that has not pushed since its token was made, and any other source (ROL-051).
    async fn daemon_build(&self, ctx: &Context<'_>) -> Result<Option<metrics::DaemonBuild>> {
        if self.metrics_source != MetricsSource::Daemon {
            return Ok(None);
        }
        schema_dependency::<DataLoader<DaemonBuildOf>>(ctx)?
            .load_one(self.id)
            .await
            .map_err(internal)
    }

    /// What the device's daemon waits for from a person at the device, when the source is
    /// DAEMON; null when it needs nothing known and for any other source (R-364).
    async fn daemon_need(&self, ctx: &Context<'_>) -> Result<Option<DaemonNeed>> {
        if self.metrics_source != MetricsSource::Daemon {
            return Ok(None);
        }
        schema_dependency::<DataLoader<DaemonNeedOf>>(ctx)?
            .load_one(self.id)
            .await
            .map_err(internal)
    }

    /// The update of the device's daemon (K8 Section 8.4), when the source is DAEMON (R-900).
    async fn update(&self, ctx: &Context<'_>) -> Result<Option<rollout::graphql::DeviceUpdate>> {
        if self.metrics_source != MetricsSource::Daemon {
            return Ok(None);
        }
        schema_dependency::<DataLoader<rollout::graphql::DeviceUpdates>>(ctx)?
            .load_one(self.id)
            .await
    }

    /// The `confirmed` and the `waiting` key of the device's daemon, the `confirmed` key first;
    /// empty for any other source (K10 Section 15.10).
    async fn device_keys(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Vec<metrics::graphql::device_keys::DeviceKey>> {
        if self.metrics_source != MetricsSource::Daemon {
            return Ok(Vec::new());
        }
        metrics::graphql::device_keys::device_keys(schema_dependency::<PgPool>(ctx)?, self.id)
            .await
            .map_err(internal)
    }

    /// The work state of the device's daemon for this hub; null when the hub holds none
    /// (USE-004, ROU-006).
    async fn work(&self, ctx: &Context<'_>) -> Result<Option<DeviceWork>> {
        schema_dependency::<DataLoader<WorkOf>>(ctx)?
            .load_one(self.id)
            .await
            .map_err(internal)
    }

    /// When the device's daemon keeps the computer awake, and what it does now (K8 Section 15).
    async fn keep_awake(&self, ctx: &Context<'_>) -> Result<DeviceKeepAwake> {
        DeviceKeepAwake::of(ctx, self).await
    }

    /// Most sessions open at once; null is no limit (RA-036).
    async fn session_limit(&self) -> Option<i32> {
        self.session_limit.map(|limit| i32::from(limit.get()))
    }

    async fn transfer(&self) -> TransferPolicy {
        self.transfer
    }

    /// The quality preset of its remote display sessions (RA-069).
    async fn quality_preset(&self) -> QualityPreset {
        self.quality_preset
    }

    /// The weak settings the client marks with a badge, from the saved settings (RA-020).
    async fn access_warnings(&self, ctx: &Context<'_>) -> Result<Vec<AccessWarning>> {
        let pinned = self.vnc.enabled
            && primed::load_one::<ServerCertificatesByDevice, _>(ctx, VncCertificateKey(self.id))
                .await?
                .map_err(internal)?
                .is_some();
        Ok(access_warnings(&self.rdp, &self.vnc, pinned))
    }

    /// The newest report of the device's Anima OS updater, when the source is DAEMON (R-905,
    /// AOS-034, AOS-046).
    async fn os_update(&self, ctx: &Context<'_>) -> Result<Option<os_updates::DeviceOsUpdate>> {
        os_updates::graphql::device_report(ctx, self).await
    }

    /// The deadline of the device's restart notice while it is ahead and no batch came for the
    /// stale time of MET-018: the device is Expected offline until then (AOS-046, MW-005, DEV-006,
    /// NOT-010).
    async fn expected_offline_until(&self, ctx: &Context<'_>) -> Result<Option<DateTime<Utc>>> {
        os_updates::graphql::expected_offline_until(ctx, self).await
    }

    /// The newest "Check this machine" of the device's Anima OS, when the source is DAEMON
    /// (AOS-048).
    async fn machine_check(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Option<machine_checks::DeviceMachineCheck>> {
        machine_checks::graphql::device_report(ctx, self).await
    }

    /// The update history of the device's Anima OS, newest first (AOS-034).
    async fn os_update_history(
        &self,
        ctx: &Context<'_>,
        #[graphql(default = 20)] first: i32,
    ) -> Result<Vec<os_updates::OsUpdateHistoryEntry>> {
        os_updates::graphql::history(ctx, self.id, first).await
    }

    async fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    async fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}
