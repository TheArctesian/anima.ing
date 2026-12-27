//! The tickets of direct sessions (K4 Section 15): the shown device redeems the ticket, so the hub sees no
//! token, only its hash (LOG-007).

use chrono::{DateTime, TimeDelta, Utc};
use session_relay::TicketHash;

use super::{Live, Redeemed, Refused};
use crate::{
    fleet::{
        events::{ClientAddr, Operator},
        sessions::tickets::PendingTicket,
    },
    ids::{DeviceId, SessionId},
};

/// A device of before direct sessions does not answer the hub, so not each start waits for it.
const UNANSWERED: TimeDelta = TimeDelta::minutes(10);

/// The one offer of a ticket that waits. While it is held, the ticket gets no other.
pub(in crate::fleet::sessions) struct Offer {
    pub(in crate::fleet::sessions) ticket: PendingTicket,
    live: Live,
}

impl Offer {
    /// Whether the ticket still waits for its client: not when it opened a tunnel through the hub.
    pub(in crate::fleet::sessions) fn waits(&self, now: DateTime<Utc>) -> bool {
        !self.ticket.is_expired(now) && self.live.state().holds_ticket(self.ticket.session)
    }

    /// Spends the ticket of `hash`, which the shown device got from the client. The hub checked the client's
    /// address when it made this offer.
    ///
    /// # Errors
    /// `Refused`, with no detail, also for the ticket of another session.
    pub(in crate::fleet::sessions) fn redeem(
        &self,
        hash: TicketHash,
        now: DateTime<Utc>,
    ) -> Result<Redeemed, Refused> {
        let session = self.ticket.session;
        self.live.redeem_when(hash, |ticket| {
            !ticket.is_expired(now) && ticket.session == session
        })
    }
}

impl Drop for Offer {
    fn drop(&mut self) {
        self.live.state().offers.remove(&self.ticket.session);
    }
}

impl Live {
    /// The ticket of `session` that waits for this operator at this address; it stays good for `/tunnel`.
    /// `None` also while the ticket has an offer.
    pub(in crate::fleet::sessions) fn offer(
        &self,
        session: SessionId,
        (operator, client): (&Operator, ClientAddr),
        now: DateTime<Utc>,
    ) -> Option<Offer> {
        let mut state = self.state();
        let ticket = state
            .tickets
            .values()
            .find(|ticket| ticket.session == session)
            .filter(|ticket| {
                ticket.operator.id == operator.id
                    && ticket.client == client
                    && !ticket.is_expired(now)
            })?
            .clone();
        let first = state.offers.insert(session);
        drop(state);
        first.then(|| Offer {
            ticket,
            live: self.clone(),
        })
    }

    /// Whether `device` can answer: it did not leave the hub without an answer a short time ago.
    pub(in crate::fleet::sessions) fn answers(&self, device: DeviceId, now: DateTime<Utc>) -> bool {
        let mut state = self.state();
        state.unanswered.retain(|_, until| now < *until);
        !state.unanswered.contains_key(&device)
    }

    pub(in crate::fleet::sessions) fn did_not_answer(&self, device: DeviceId, now: DateTime<Utc>) {
        self.state().unanswered.insert(device, now + UNANSWERED);
    }
}
