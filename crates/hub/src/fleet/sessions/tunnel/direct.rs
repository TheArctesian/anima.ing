//! A direct session at the hub (K4 Section 15): the hub permits it, gives the shown device the credential, and
//! records the end. No picture and no input passes here.
//!
//! The address of a session, its credential and the hash of its ticket reach no log (LOG-007).

mod control;
mod session;
#[cfg(test)]
mod tests;
mod way;

use std::{io::ErrorKind, time::Duration};

use session_relay::control::FromDevice;
use tokio::time::{Instant, timeout_at};
use zeroize::Zeroizing;

use self::control::Control;
pub(in crate::fleet::sessions) use self::way::HubReason;
use super::{opening::Checks, route::Timing};
use crate::{
    fleet::{
        credentials::Vault,
        events::{ClientAddr, Operator},
        sessions::{Error, Live, Missing, end::Records, find_device},
        targets::{self, Showing, ViewerKey},
    },
    ids::SessionId,
};

/// The shown device gives its address in this time, or the session goes through the hub.
const ADDRESS_WAIT: Duration = Duration::from_secs(4);
/// From the credential to the gateway of the shown device that is ready. The device itself waits 10 s for it.
const OPENED_WAIT: Duration = Duration::from_secs(15);

/// What the hub decides and records a direct session with.
#[derive(Clone)]
pub(in crate::fleet::sessions) struct Direct {
    records: Records,
    vault: Vault,
    live: Live,
    pub(super) timing: Timing,
    pub(super) address_wait: Duration,
    pub(super) opened_wait: Duration,
}

impl Direct {
    pub(in crate::fleet::sessions) fn new(records: Records, vault: &Vault, live: &Live) -> Self {
        Self {
            records,
            vault: vault.clone(),
            live: live.clone(),
            timing: Timing::default(),
            address_wait: ADDRESS_WAIT,
            opened_wait: OPENED_WAIT,
        }
    }

    fn checks(&self) -> Checks<'_> {
        Checks {
            db: &self.records.db,
            vault: &self.vault,
            policy: self.live.policy(),
            timing: self.timing,
        }
    }
}

/// Who asks for a direct session, and the key that the link of their computer made for it.
#[derive(Clone, Copy)]
pub(in crate::fleet::sessions) struct Asked<'a> {
    pub(in crate::fleet::sessions) session: SessionId,
    pub(in crate::fleet::sessions) operator: &'a Operator,
    pub(in crate::fleet::sessions) client: ClientAddr,
    pub(in crate::fleet::sessions) viewer: &'a ViewerKey,
}

pub(in crate::fleet::sessions) enum Way {
    /// The address of the shown device for this session: a secret, for this client only (LNK-008).
    Direct(Zeroizing<String>),
    /// The ticket stays good for `/tunnel`.
    ThroughHub(HubReason),
}

/// Asks the shown device for an address. From then on a task holds its control stream to the end of the session.
///
/// # Errors
/// `NotFound` when no ticket of the session waits for this operator at this address; a failed read of the device.
pub(in crate::fleet::sessions) async fn open(
    direct: Direct,
    asked: Asked<'_>,
) -> Result<Way, Error> {
    let now = direct.records.clock.now();
    let offer = direct
        .live
        .offer(asked.session, (asked.operator, asked.client), now)
        .ok_or(Error::NotFound(Missing::Session(asked.session)))?;
    let device = find_device(&direct.records.db, offer.ticket.device).await?;
    let ends = match way::ends(&offer.ticket, &device) {
        Ok(ends) => ends,
        Err(reason) => return Ok(Way::ThroughHub(reason)),
    };
    if !direct.live.answers(device.id, now) {
        return Ok(Way::ThroughHub(HubReason::NotAnswered));
    }
    let showing = Showing {
        device: ends.shown,
        client: ends.client,
        viewer: asked.viewer,
    };
    let due = Instant::now() + direct.address_wait;
    let dialled = targets::direct_session(direct.live.policy(), showing);
    let reached = match timeout_at(due, dialled)
        .await
        .unwrap_or_else(|_| Err(ErrorKind::TimedOut.into()))
    {
        Ok(reached) => reached,
        Err(error) => {
            if error.kind() == ErrorKind::TimedOut {
                direct.live.did_not_answer(device.id, now);
            }
            return Ok(Way::ThroughHub(way::refused(error.kind())));
        }
    };
    let mut control = Control::new(reached);
    let Ok(Ok(FromDevice::Offer { address })) = timeout_at(due, control.next()).await else {
        return Ok(Way::ThroughHub(HubReason::NotAnswered));
    };
    tokio::spawn(session::run(direct, control, offer, ends));
    Ok(Way::Direct(address))
}
