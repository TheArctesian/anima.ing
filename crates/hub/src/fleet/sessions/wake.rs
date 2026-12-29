//! Wake-on-LAN for a device: first through a device of the link on its network (TRL-004), else
//! through the site's wake relay over the hub's SSH link (RA-031, RA-075, VPN-006, D-4, P2-003).
//! `wake` sends whatever the device's state; `startSession` decides whether a start needs it.
//! [`wake`] writes the event with the caller's actor kind; `wakeDevice` writes the audit entry (LOG-005, LOG-013).
//! No event, audit entry or error holds a host, an address, the MAC address or the relay's output (LOG-007).

#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

pub(super) mod graphql;
mod link;
mod refusal;
mod relay;
#[cfg(test)]
mod tests;

use std::path::Path;

use chrono::{DateTime, Utc};
use serde_json::json;
use sqlx::PgPool;

use crate::{
    fleet::{
        credentials,
        devices::{self, Device},
        events::{
            self, ActorKind, AuditAction, AuditTarget, Bus, NewAudit, NewEvent, Severity, Source,
        },
        sessions::Actor,
        ssh::{LinkError, link as ssh_link},
        targets::AddressPolicy,
    },
    ids::DeviceId,
};

/// What a wake reaches: the records, the credentials, the outbound rule, the events, and the
/// control socket of the link (`None` on a hub without a link).
#[derive(Clone, Copy)]
pub struct WakeStores<'a> {
    pub db: &'a PgPool,
    pub vault: &'a credentials::Vault,
    pub policy: &'a AddressPolicy,
    pub bus: &'a Bus,
    pub link: Option<&'a Path>,
}

/// How a packet left (K1 `WakeRoute`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, async_graphql::Enum)]
pub enum WakeRoute {
    /// A device of the link on the network of the device (TRL-004).
    LinkDevice,
    /// The wake relay of the device's site, over SSH (RA-031).
    SiteRelay,
}

/// A Wake-on-LAN packet that a device sent (K1 `WakeResult`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WakeSent {
    pub sent_at: DateTime<Utc>,
    /// The device that sent it: the device of the link or the wake relay.
    pub relay: DeviceId,
    pub relay_name: String,
    pub route: WakeRoute,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("device {0} not found")]
    NotFound(DeviceId),
    #[error("the device has no MAC address")]
    NoMacAddress,
    #[error("the device's site has no wake relay")]
    NoRelay,
    #[error("the device is its own site's wake relay")]
    RelayIsDevice,
    #[error("the SSH link to the wake relay failed")]
    Link(#[source] LinkError),
    #[error("wakeonlan on the wake relay did not succeed")]
    NotSent,
    /// The devices of the link that were asked sent no packet, and then the relay failed.
    #[error("no device of the link sent the packet")]
    AfterLink(#[source] Box<Error>),
    #[error("device store error")]
    Devices(#[source] devices::Error),
    #[error("event store error")]
    Events(#[from] events::Error),
    #[error("database error")]
    Database(#[from] sqlx::Error),
}

impl Error {
    /// The fixed sentence for the operator; it holds no name, host, address or output
    /// (LOG-005, LOG-007).
    #[must_use]
    pub fn sentence(&self) -> String {
        refusal::sentence(self)
    }
}

/// A failed event write is logged and does not change the result.
///
/// # Errors
/// `NotFound` for an unknown device; the [`Error`] for the first step that fails.
pub async fn wake(
    stores: &WakeStores<'_>,
    device: DeviceId,
    by: ActorKind,
    now: DateTime<Utc>,
) -> Result<WakeSent, Error> {
    let device = devices::get(stores.db, device)
        .await
        .map_err(|error| match error {
            devices::Error::NotFound(_) => Error::NotFound(device),
            other => Error::Devices(other),
        })?;
    let sent = attempt(stores, &device, now).await;
    report(stores, (&device, by), &sent, now).await;
    sent
}

/// The link first, then the relay; no event.
pub(in crate::fleet::sessions) async fn attempt(
    stores: &WakeStores<'_>,
    device: &Device,
    now: DateTime<Utc>,
) -> Result<WakeSent, Error> {
    let mac = device.mac_address.ok_or(Error::NoMacAddress)?;
    let tried = link::send(stores, device, mac, now).await;
    if let Some(sender) = tried.sender {
        return Ok(WakeSent {
            sent_at: now,
            relay: sender.id,
            relay_name: sender.name,
            route: WakeRoute::LinkDevice,
        });
    }
    let relayed = through_relay(stores, device, mac, now).await;
    match relayed {
        Err(error) if tried.asked > 0 => Err(Error::AfterLink(Box::new(error))),
        other => other,
    }
}

async fn through_relay(
    stores: &WakeStores<'_>,
    device: &Device,
    mac: devices::MacAddress,
    now: DateTime<Utc>,
) -> Result<WakeSent, Error> {
    let relay = devices::wake_relay(stores.db, device.site)
        .await
        .map_err(Error::Devices)?;
    let relay = relay::chosen(device, relay)?;
    let mut link = ssh_link(stores.db, stores.vault, stores.policy, &relay, now)
        .await
        .map_err(Error::Link)?;
    relay::send(&mut link, &relay, mac).await?;
    Ok(WakeSent {
        sent_at: now,
        relay: relay.id,
        relay_name: relay.name,
        route: WakeRoute::SiteRelay,
    })
}

/// Writes the event of `sent`; a failed write is logged.
pub(in crate::fleet::sessions) async fn report(
    stores: &WakeStores<'_>,
    (device, by): (&Device, ActorKind),
    sent: &Result<WakeSent, Error>,
    now: DateTime<Utc>,
) {
    if let Err(error) = record(stores.db, stores.bus, event(device, sent, by), now).await {
        tracing::error!(device = %device.id, %error, "the event of a Wake-on-LAN could not be written");
    }
}

fn event(device: &Device, sent: &Result<WakeSent, Error>, actor: ActorKind) -> NewEvent {
    let (severity, message) = match sent {
        Ok(sent) => (Severity::Info, sent_sentence(sent)),
        Err(error) => (Severity::Error, error.sentence()),
    };
    NewEvent {
        severity,
        source: Source::Session,
        device: Some((device.id, device.name.clone())),
        message,
        actor,
    }
}

fn sent_sentence(sent: &WakeSent) -> String {
    match sent.route {
        WakeRoute::LinkDevice => format!(
            "Sent a Wake-on-LAN packet through {}, a device of the link on the same network.",
            sent.relay_name
        ),
        WakeRoute::SiteRelay => format!(
            "Sent a Wake-on-LAN packet through the wake relay {}.",
            sent.relay_name
        ),
    }
}

async fn record(db: &PgPool, bus: &Bus, event: NewEvent, now: DateTime<Utc>) -> Result<(), Error> {
    let mut tx = db.begin().await?;
    events::record(&mut tx, bus, now, event).await?;
    tx.commit().await?;
    Ok(())
}

pub(in crate::fleet::sessions) async fn audit(
    db: &PgPool,
    by: &Actor,
    device: DeviceId,
    sent: &Result<WakeSent, Error>,
) -> Result<(), Error> {
    let change = match sent {
        Ok(sent) => json!({
            "relayId": sent.relay.to_string(),
            "relayName": sent.relay_name,
            "route": match sent.route {
                WakeRoute::LinkDevice => "link_device",
                WakeRoute::SiteRelay => "site_relay",
            },
        }),
        Err(error) => json!({ "sent": false, "reason": error.sentence() }),
    };
    let entry = NewAudit {
        operator: by.operator.clone(),
        action: AuditAction::Wake,
        target: AuditTarget::Device(device),
        client: by.client,
        change,
    };
    let mut tx = db.begin().await?;
    events::audit(&mut tx, by.at, entry).await?;
    tx.commit().await?;
    Ok(())
}
