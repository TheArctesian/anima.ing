//! The first way of a wake: a device of the link that shares a network with the device sends the
//! packet to the broadcast address of each of its own interfaces (TRL-004).
//!
//! The hub asks on its dial socket `wake <link address> <mac>` and reads one word. A device link
//! older than TRL-004 does not know the request and the link answers `timeout`. A fault of this
//! way is logged with its kind only and the wake goes on to the wake relay (LOG-007).

use std::{collections::HashMap, net::IpAddr};

use chrono::{DateTime, TimeDelta, Utc};

use super::WakeStores;
use crate::{
    fleet::{
        devices::{self, Device, MacAddress, network::NetworkInterface},
        link::{self, Presence},
        targets::{self, AddressPolicy},
    },
    ids::DeviceId,
};

/// At most this many devices of the link are asked, each with the 15 seconds of the dial socket.
pub(super) const MAX_SENDERS: usize = 3;

/// A device of the link writes a line each 15 seconds; the hub link closes a stream after three
/// missed lines (45 s, HMD-047), so an older sign is a device that is gone.
const PRESENT: TimeDelta = TimeDelta::seconds(45);

/// What the link did: the device that sent the packet, and how many devices were asked.
#[derive(Debug, Default)]
pub(super) struct Tried {
    pub(super) sender: Option<Device>,
    pub(super) asked: usize,
}

/// The devices that may send the packet for `target`, by name: each is on the link now, is not
/// `target`, and has a wired or wireless network that the last report of `target` also has.
pub(super) fn senders(
    target: &Device,
    devices: Vec<Device>,
    (presence, reported): (&[Presence], &HashMap<DeviceId, Vec<NetworkInterface>>),
    now: DateTime<Utc>,
) -> Vec<Device> {
    let Some(networks) = reported.get(&target.id) else {
        return Vec::new();
    };
    let present = |device: &Device| {
        let Ok(host) = device.host.parse::<IpAddr>() else {
            return false;
        };
        targets::on_link(host)
            && presence.iter().any(|listed| {
                listed.address == host && listed.seen.is_some_and(|seen| now - seen <= PRESENT)
            })
    };
    let mut chosen: Vec<Device> = devices
        .into_iter()
        .filter(|device| device.id != target.id && present(device))
        .filter(|device| {
            reported
                .get(&device.id)
                .is_some_and(|own| devices::network::share_network(own, networks))
        })
        .collect();
    chosen.sort_by(|one, other| one.name.cmp(&other.name));
    chosen.truncate(MAX_SENDERS);
    chosen
}

/// Asks the devices of [`senders`] in turn until one sends the packet.
pub(super) async fn send(
    stores: &WakeStores<'_>,
    target: &Device,
    mac: MacAddress,
    now: DateTime<Utc>,
) -> Tried {
    let chosen = match candidates(stores, target, now).await {
        Ok(chosen) => chosen,
        Err(fault) => {
            tracing::warn!(
                domain = "sessions",
                fault,
                "no device of the link was asked to wake a device"
            );
            return Tried::default();
        }
    };
    ask(stores.policy, chosen, mac).await
}

/// Asks each of `chosen` in turn on the dial socket of `policy`; the first `ok` ends the turns.
async fn ask(policy: &AddressPolicy, chosen: Vec<Device>, mac: MacAddress) -> Tried {
    let mut tried = Tried::default();
    for sender in chosen {
        let Ok(IpAddr::V6(address)) = sender.host.parse::<IpAddr>() else {
            continue;
        };
        tried.asked += 1;
        let Err(error) = targets::wake_through(policy, address, mac.octets()).await else {
            tried.sender = Some(sender);
            return tried;
        };
        let kind = error.kind();
        tracing::info!(
            domain = "sessions",
            device = %sender.id,
            ?kind,
            "a device of the link sent no Wake-on-LAN packet"
        );
    }
    tried
}

/// The reads of [`senders`]; nothing is read past the first that finds no candidate.
async fn candidates(
    stores: &WakeStores<'_>,
    target: &Device,
    now: DateTime<Utc>,
) -> Result<Vec<Device>, &'static str> {
    let Some(control) = stores.link else {
        return Ok(Vec::new());
    };
    let unreadable = |_| "the reported network interfaces cannot be read";
    let own = devices::network_interfaces(stores.db, &[target.id])
        .await
        .map_err(unreadable)?;
    if own.is_empty() {
        return Ok(Vec::new());
    }
    let presence = link::presence(control).await?;
    let all = devices::list(stores.db).await.map_err(unreadable)?;
    let ids: Vec<DeviceId> = all.iter().map(|device| device.id).collect();
    let reported = devices::network_interfaces(stores.db, &ids)
        .await
        .map_err(unreadable)?;
    Ok(senders(target, all, (&presence, &reported), now))
}
