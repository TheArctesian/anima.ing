//! Device inventory: sites, devices, tags and the SSH, RDP and VNC settings.

#[path = "devices/storage/folders.rs"]
pub(crate) mod folders;
pub mod graphql;
mod hub_device;
pub(crate) mod keep_awake;
mod loaders;
mod mac;
pub(crate) mod map;
mod model;
pub mod network;
mod page;
mod records;
mod remote;
mod rules;
mod screen_sharing;
mod store;
#[cfg(test)]
mod tests;
mod text;
mod warnings;
mod work;

use std::num::NonZeroU8;

use daemon_core::wire::VncReport;
use sqlx::{PgConnection, PgExecutor, PgPool};
use uuid::Uuid;

use crate::api_errors::field_names;
use crate::fleet::{
    credentials::{self, EnteredBy, PasswordKind, Secret, Vault},
    events::{self, Trail},
};
use crate::ids::{DeviceId, SiteId};

pub use hub_device::{LinkComputer, ensure_hub_device, ensure_link_computer};
pub use loaders::{DevicesById, DevicesBySite, SitesById};
pub use mac::{MacAddress, MacAddressError, MacAddressSource};
pub use model::{Device, Distribution, OperatingSystem, Site, SshAuth, SshSettings};
pub use remote::{
    MetricsSource, QualityPreset, RdpSecurity, RdpSettings, ResizeMethod, TransferPolicy,
    VncSettings,
};
pub use rules::FieldError;
pub use screen_sharing::{SCREEN_SHARING_PORT, ScreenSharingSetup, SetupState};
pub(super) use store::stale_reporters;
pub use work::{DeviceWork, WorkStates, WorkUnreadable};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    Device(DeviceId),
    Site(SiteId),
}

impl std::fmt::Display for Missing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Device(id) => write!(f, "device {id}"),
            Self::Site(id) => write!(f, "site {id}"),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0} not found")]
    NotFound(Missing),
    #[error("input is not valid: {}", field_names(.0))]
    Validation(Vec<FieldError>),
    #[error("database error")]
    Database(#[from] sqlx::Error),
    /// The audit entry or the event of the hub's own device.
    #[error("the audit entry cannot be written")]
    Trail(#[source] events::Error),
    /// The credential store; its message names no secret (LOG-007).
    #[error("the credential cannot be stored")]
    Credential(#[source] credentials::Error),
}

/// What the hub did with a daemon's screen-sharing report (K8 Section 11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenSharingReported {
    /// Stored: the answer is `204`.
    Taken,
    /// The password is missing with `set`, or present without it (`MALFORMED`).
    Malformed,
    /// The request is not the device's open one (`409 STALE`).
    Stale,
}

/// The device with this id, with its tags and SSH settings.
///
/// # Errors
/// `NotFound` when there is no such device.
pub async fn get(db: &PgPool, id: DeviceId) -> Result<Device, Error> {
    store::get(db, id).await
}

/// Every device, in byte order of the name.
///
/// # Errors
/// `Database` when the query fails.
pub async fn list(db: &PgPool) -> Result<Vec<Device>, Error> {
    store::all(db).await
}

/// The devices of kind `hub`: the computer that runs the hub (R-908 item 2).
///
/// # Errors
/// `Database` when the query fails.
pub async fn hub_computers(db: &PgPool) -> Result<Vec<DeviceId>, Error> {
    let all = store::all(db).await?;
    Ok(all
        .into_iter()
        .filter(|device| hub_device::is_hub_kind(&device.kind))
        .map(|device| device.id)
        .collect())
}

/// Every site, in name order (VPN-009).
///
/// # Errors
/// `Database` when the query fails.
pub async fn sites(db: &PgPool) -> Result<Vec<Site>, Error> {
    store::list_sites(db).await
}

/// Records the Linux distribution read from the device (DEV-016). The device keeps its
/// `updated_at`: the operator did not change it. An equal value or a changed metrics source writes nothing.
///
/// # Errors
/// `Database` when the write fails. A deleted device is not an error: nothing is written.
pub async fn record_distribution(
    db: impl sqlx::PgExecutor<'_>,
    id: DeviceId,
    distribution: &Distribution,
    source: Option<MetricsSource>,
) -> Result<(), Error> {
    store::set_distribution(db, id, distribution, source).await
}

/// Records the operating system detected over SSH or by the Android reporter while the stored one is Other
/// (DEV-025); returns whether it was written. An operating system the operator chose is never
/// changed, and the device keeps its `updated_at`: the operator did not change it.
///
/// # Errors
/// `Database` when the write fails. A deleted device is not an error: nothing is written.
pub async fn record_detected_os(
    db: impl sqlx::PgExecutor<'_>,
    id: DeviceId,
    os: OperatingSystem,
) -> Result<bool, Error> {
    store::set_detected_os(db, id, os).await
}

/// Replaces the network interfaces that the daemon of `id` reported (RA-075, TRL-004), and
/// fills the device's MAC address from them when it has none, with one event that holds no
/// address (LOG-007). A MAC address that the operator typed, or that the hub filled before, is
/// never changed.
///
/// # Errors
/// `Database` when a write fails; `Trail` when the event cannot be written.
pub async fn record_network(
    conn: &mut PgConnection,
    (bus, now): (&events::Bus, chrono::DateTime<chrono::Utc>),
    (id, name): (DeviceId, &str),
    found: &[network::NetworkInterface],
) -> Result<(), Error> {
    store::replace_interfaces(conn, id, found, now).await?;
    let Some(mac) = network::reported_mac(found) else {
        return Ok(());
    };
    if store::fill_reported_mac(&mut *conn, id, mac).await? {
        let filled = events::NewEvent {
            severity: events::Severity::Info,
            source: events::Source::Metrics,
            device: Some((id, name.to_owned())),
            message: format!(
                "The MAC address of {name} was taken from the network interfaces that its \
                 daemon reported."
            ),
            actor: events::ActorKind::Hub,
        };
        events::record(conn, bus, now, filled)
            .await
            .map_err(Error::Trail)?;
    }
    Ok(())
}

/// The network interfaces last reported by each of `ids` that has a report (TRL-004).
///
/// # Errors
/// `Database` when the read fails.
pub async fn network_interfaces(
    db: &PgPool,
    ids: &[DeviceId],
) -> Result<std::collections::HashMap<DeviceId, Vec<network::NetworkInterface>>, Error> {
    store::interfaces_of(db, ids).await
}

/// # Errors
/// `NotFound` when there is no such device.
pub async fn in_maintenance(db: &PgPool, id: DeviceId) -> Result<bool, Error> {
    store::in_maintenance(db, id).await
}

/// The device that sends Wake-on-LAN packets at the site, if one is set.
///
/// # Errors
/// `NotFound` when there is no such site.
pub async fn wake_relay(db: &PgPool, site: SiteId) -> Result<Option<Device>, Error> {
    store::wake_relay(db, site).await
}

/// The device whose host is `host`, if there is one (CVM-030).
///
/// # Errors
/// `Database` when the read fails.
pub async fn at_host(db: &PgPool, host: &str) -> Result<Option<DeviceId>, Error> {
    let mut conn = db.acquire().await?;
    let device = store::device_at_host(&mut conn, host).await?;
    Ok(device.map(|device| device.id))
}

/// The device whose newest install claim is one of `claims`, each a SHA-256 (CVM-033). Of two, the
/// one that was added last.
///
/// # Errors
/// `Database` when the read fails.
pub async fn of_install_claims(db: &PgPool, claims: &[Vec<u8>]) -> Result<Option<DeviceId>, Error> {
    store::device_of_claims(db, claims).await
}

/// The device at each of `addresses` that exactly one device has, as its host or on an interface
/// that its daemon reported (CVM-033).
///
/// # Errors
/// `Database` when the read fails.
pub async fn at_addresses(
    db: &PgPool,
    addresses: &[String],
) -> Result<std::collections::HashMap<String, DeviceId>, Error> {
    store::at_addresses(db, addresses).await
}

/// Locks the device row (`FOR UPDATE`) until the caller's transaction ends, so no other
/// transaction changes or deletes the device meanwhile. A transaction that writes rows deleted
/// with the device takes this first, the order a device delete takes the rows in, so the two
/// cannot deadlock.
///
/// # Errors
/// `NotFound` when there is no such device.
pub async fn lock(conn: &mut PgConnection, id: DeviceId) -> Result<(), Error> {
    store::lock_device(conn, id).await
}

/// Lock a device and read the revision used by a Hosting approval.
pub(crate) async fn lock_hosting_revision(
    conn: &mut PgConnection,
    id: DeviceId,
) -> Result<chrono::DateTime<chrono::Utc>, Error> {
    lock(conn, id).await?;
    Ok(store::fetch(conn, id).await?.updated_at)
}

/// The address of the device, read in the caller's transaction.
///
/// # Errors
/// `NotFound` when there is no such device.
pub async fn host_in(conn: &mut PgConnection, id: DeviceId) -> Result<String, Error> {
    Ok(store::fetch(conn, id).await?.host)
}

/// Locks the device row as [`lock`] does and returns its metrics source as it is now, so the
/// caller's transaction acts on a source no other transaction can change before it ends
/// (MET-011, MET-018).
///
/// # Errors
/// `NotFound` when there is no such device.
pub async fn lock_metrics_source(
    conn: &mut PgConnection,
    id: DeviceId,
) -> Result<MetricsSource, Error> {
    store::lock_metrics_source(conn, id).await
}

/// Reads the exact threshold source generation under the device lock (H125).
///
/// # Errors
/// `NotFound` for a removed device, or `Database` if it could not be read.
pub async fn threshold_source_generation(
    conn: &mut PgConnection,
    id: DeviceId,
) -> Result<uuid::Uuid, Error> {
    store::threshold_source_generation(conn, id).await
}

/// Sets the device's metrics source to `daemon` in the caller's transaction, which stops SSH
/// collection for it, and returns the device's name (MET-011, R-092 D-7).
///
/// # Errors
/// `NotFound` when there is no such device.
pub async fn use_daemon_metrics(conn: &mut PgConnection, id: DeviceId) -> Result<String, Error> {
    store::set_daemon_source(conn, id).await
}

/// The most live sessions the device allows, `None` for no limit (RA-036).
///
/// # Errors
/// `NotFound` when there is no such device.
pub async fn session_limit<'e>(
    db: impl PgExecutor<'e>,
    id: DeviceId,
) -> Result<Option<NonZeroU8>, Error> {
    store::remote::session_limit(db, id).await
}

/// Initializes untouched VNC settings on the authenticated private daemon device.
///
/// # Errors
/// Returns a database error when device settings cannot be read or written.
pub async fn configure_private_vnc(
    conn: &mut PgConnection,
    device: DeviceId,
    user: &str,
) -> Result<bool, Error> {
    let found = store::fetch(&mut *conn, device).await?;
    let private = found
        .host
        .parse::<std::net::Ipv6Addr>()
        .is_ok_and(|ip| ip.segments()[..3] == [0xfd41, 0x4e49, 0x4d41]);
    if private
        && found.metrics_source == MetricsSource::Daemon
        && found.kind != "hub"
        && daemon_core::inventory::is_remote_user(user)
    {
        return store::automatic::configure_vnc(conn, device, user).await;
    }
    Ok(false)
}

/// Initializes untouched connection settings for a private, enrolled device.
///
/// # Errors
/// Returns a database error if the device or its settings cannot be read or written.
pub async fn configure_private_access(
    conn: &mut PgConnection,
    device: DeviceId,
    access: &daemon_core::inventory::RemoteAccess,
) -> Result<bool, Error> {
    let found = store::fetch(&mut *conn, device).await?;
    let private = found
        .host
        .parse::<std::net::Ipv6Addr>()
        .is_ok_and(|ip| ip.segments()[..3] == [0xfd41, 0x4e49, 0x4d41]);
    if private
        && found.metrics_source == MetricsSource::Daemon
        && found.kind != "hub"
        && access.accepted()
    {
        return store::automatic::configure(conn, device, access).await;
    }
    Ok(false)
}

/// The request ID of the device's pending screen-sharing setup, for the `screenSharing` member of
/// `Accepted` (K8 Section 11).
///
/// # Errors
/// `Database` when the read fails.
pub async fn screen_sharing_asked<'e>(
    db: impl PgExecutor<'e>,
    device: DeviceId,
) -> Result<Option<Uuid>, Error> {
    store::screen_sharing::pending(db, device).await
}

/// Takes a daemon's report for its own `device` in one transaction (K8 Section 11; LVS-005,
/// LVS-006): with `set`, stores the password as the device's VNC credential (source `Daemon`),
/// turns VNC on at port 5900 with no user name, and finishes the request; writes one audit
/// entry and one event that never hold the password (LOG-007).
///
/// # Errors
/// `NotFound`, `Database`, `Credential` or `Trail`.
pub async fn report_screen_sharing(
    db: &PgPool,
    vault: &Vault,
    (device, report): (DeviceId, VncReport),
    trail: Trail<'_>,
) -> Result<ScreenSharingReported, Error> {
    let now = trail.now;
    let mut tx = db.begin().await?;
    let open = store::screen_sharing::locked(&mut tx, device).await?;
    let asked = (report.request, report.outcome, report.password.is_some());
    let finish = match screen_sharing::judge(open.as_ref(), asked) {
        Ok(finish) => finish,
        Err(screen_sharing::Refused::Malformed) => return Ok(ScreenSharingReported::Malformed),
        Err(screen_sharing::Refused::Stale) => return Ok(ScreenSharingReported::Stale),
    };
    let found = store::fetch(&mut *tx, device).await?;
    if let Some(password) = report.password {
        let secret = Secret::new(password.expose().as_bytes().to_vec());
        drop(password);
        let stored = (PasswordKind::Vnc, secret, EnteredBy::Daemon);
        credentials::store_password_by(&mut tx, vault, (device, &found.host), stored)
            .await
            .map_err(Error::Credential)?;
        store::screen_sharing::turn_on_vnc(&mut tx, device).await?;
    }
    if finish.finishes_row {
        let finished = (finish.state, finish.message, now);
        store::screen_sharing::finish(&mut tx, device, finished).await?;
    }
    let entry = graphql::trail::screen_sharing_reported(&found, (report.request, finish));
    trail.write(&mut tx, entry).await.map_err(Error::Trail)?;
    tx.commit().await?;
    Ok(ScreenSharingReported::Taken)
}
