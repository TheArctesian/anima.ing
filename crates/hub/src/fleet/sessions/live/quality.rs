//! What the hub hears of the quality of each open tunnel (RA-067), under a lock of its own, so a
//! report never waits on a ticket. It holds numbers and a link address only, no session content
//! (RA-008).

use std::{
    collections::HashMap,
    net::IpAddr,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use session_relay::{ClientReport, GatewayLag};

use super::Live;
use crate::{
    fleet::sessions::quality::{Quality, QualityNumbers},
    ids::SessionId,
};

/// The newest numbers of a live session, and the address of its device on the link, if the
/// session goes through the link (HMD-048).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveQuality {
    pub numbers: QualityNumbers,
    pub link: Option<IpAddr>,
    /// The picture and the input do not pass the hub (DRS-008).
    pub direct: bool,
}

#[derive(Default)]
struct Heard {
    quality: Quality,
    link: Option<IpAddr>,
    direct: bool,
}

#[derive(Clone, Default)]
pub(super) struct Board(Arc<Mutex<HashMap<SessionId, Heard>>>);

impl Board {
    /// Takes over a poisoned lock: no critical section here panics between two writes.
    fn heard(&self) -> MutexGuard<'_, HashMap<SessionId, Heard>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn through_link(&self, session: SessionId, address: IpAddr) {
        self.heard().entry(session).or_default().link = Some(address);
    }

    pub(super) fn went_direct(&self, session: SessionId, address: IpAddr) {
        let mut heard = self.heard();
        let heard = heard.entry(session).or_default();
        heard.link = Some(address);
        heard.direct = true;
    }

    pub(super) fn hear_client(&self, session: SessionId, report: ClientReport) {
        let mut heard = self.heard();
        heard
            .entry(session)
            .or_default()
            .quality
            .hear_client(report);
    }

    pub(super) fn hear_gateway(&self, session: SessionId, lag: GatewayLag) {
        let mut heard = self.heard();
        heard.entry(session).or_default().quality.hear_gateway(lag);
    }

    pub(super) fn summary(&self, session: SessionId) -> Option<QualityNumbers> {
        self.heard().get(&session)?.quality.summary()
    }

    pub(super) fn forget(&self, session: SessionId) {
        self.heard().remove(&session);
    }

    fn get(&self, session: SessionId) -> Option<LiveQuality> {
        let heard = self.heard();
        let heard = heard.get(&session)?;
        let numbers = heard.quality.newest();
        let heard_any = numbers.reports > 0 || numbers.gateway_round_trip_ms.is_some();
        heard_any.then_some(LiveQuality {
            numbers,
            link: heard.link,
            direct: heard.direct,
        })
    }
}

impl Live {
    /// The newest numbers of the open tunnel of `session`; `None` before the first number.
    #[must_use]
    pub fn quality(&self, session: SessionId) -> Option<LiveQuality> {
        self.quality.get(session)
    }
}
