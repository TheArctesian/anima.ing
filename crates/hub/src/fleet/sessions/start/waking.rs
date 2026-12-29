//! Waking a Down device before its session starts (K4 Section 1, RA-031, TRL-004, VPN-006).
//!
//! A wake that fails does not stop the start: the wake wrote its Error event with the reason,
//! and the ticket carries the same sentence. No log or error here holds a host, an address or
//! the MAC address (LOG-007).

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::fleet::{
    credentials::Vault,
    devices::Device,
    events::{ActorKind, Bus},
    sessions::{
        WakeError, WakeSent,
        wake::{self, WakeStores},
    },
    targets::AddressPolicy,
};

/// What `start` needs to wake the device first; without it `start` sends no packet. Sessions
/// never read a device's status themselves; the caller says.
#[derive(Clone, Debug)]
pub struct Waking {
    /// The device is Down as checks judge it (`Device.status`).
    pub asleep: bool,
    pub vault: Vault,
    pub policy: AddressPolicy,
    pub bus: Bus,
    /// The control socket of the link, to find a device of the link that sends the packet.
    pub link: Option<PathBuf>,
}

/// What `startSession` did about the sleep of its device (K1 `SessionTicket.wake` and
/// `wakeNotSent`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Woken {
    /// The device is not Down, or the start had no [`Waking`].
    #[default]
    NotAsked,
    Sent(WakeSent),
    /// The device is Down and no packet left; the fixed sentence says why.
    NotSent(String),
}

/// The wake of `device` at `now`, for the start a request of kind `by` asked for; the wake's
/// event records `by` (LOG-013). Nothing was tried for a device with no MAC address, or with no
/// device of the link and no wake relay to send it, so that writes no event.
pub(super) async fn woken(
    db: &PgPool,
    (device, by): (&Device, ActorKind),
    waking: &Waking,
    now: DateTime<Utc>,
) -> Woken {
    if !waking.asleep {
        return Woken::NotAsked;
    }
    let stores = WakeStores {
        db,
        vault: &waking.vault,
        policy: &waking.policy,
        bus: &waking.bus,
        link: waking.link.as_deref(),
    };
    let sent = wake::attempt(&stores, device, now).await;
    if !matches!(sent, Err(WakeError::NoMacAddress | WakeError::NoRelay)) {
        wake::report(&stores, (device, by), &sent, now).await;
    }
    match sent {
        Ok(sent) => Woken::Sent(sent),
        Err(error) => {
            tracing::warn!(device = %device.id, %error, "the session starts without a Wake-on-LAN packet");
            Woken::NotSent(error.sentence())
        }
    }
}
