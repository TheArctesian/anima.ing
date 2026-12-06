//! K4 device screen tickets. Lease authority stays with the hub lease store.

use std::{
    collections::HashMap,
    num::NonZeroU32,
    sync::{Mutex, MutexGuard, PoisonError},
};

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{
    Refused,
    tickets::{LIFETIME, TOKEN_BYTES, TicketHash, TicketToken, hash_of},
};
use crate::{
    clock::Clock,
    fleet::{access::TokenKind, events::ClientAddr},
    ids::{DeviceId, OperatorId, TokenId},
};

pub mod relay;
pub use route::{node_deadline_in, router};
pub(super) mod graphql;
mod route;

pub const PATH: &str = "/device-screen";
pub const PROTOCOL: &str = "anima-device-screen-v1";
const MAX_PENDING: usize = 128;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Access {
    Holder,
    Operator,
}

/// Produced from an authorized, ready lease by K1. Contains the token ID, never its value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Binding {
    pub account: OperatorId,
    pub token: TokenId,
    pub token_kind: TokenKind,
    pub lease: Uuid,
    pub generation: NonZeroU32,
    pub node: DeviceId,
    pub access: Access,
    pub client: ClientAddr,
}

pub struct Issued {
    token: TicketToken,
    expires_at: DateTime<Utc>,
}

impl Issued {
    pub(super) fn into_ticket(self, session: crate::ids::SessionId) -> super::Ticket {
        super::Ticket::for_path(session, self.token, self.expires_at, PATH)
    }

    #[must_use]
    pub fn token(&self) -> &str {
        self.token.expose()
    }

    #[must_use]
    pub const fn expires_at(&self) -> DateTime<Utc> {
        self.expires_at
    }
}

struct Pending {
    binding: Binding,
    expires_at: DateTime<Utc>,
}

#[derive(Default)]
pub struct Tickets(Mutex<HashMap<TicketHash, Pending>>);

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("no device screen ticket can be issued now")]
pub struct Unavailable;

pub struct Presented<'a> {
    pub token: &'a str,
    pub path: &'a str,
    pub client: ClientAddr,
}

impl Tickets {
    fn held(&self) -> MutexGuard<'_, HashMap<TicketHash, Pending>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Issue a hash-only, single-use ticket. The caller supplies the current lease deadline,
    /// also capped by the authenticating session's expiry.
    ///
    /// # Errors
    ///
    /// Refuses an expired grant, an unavailable OS random source or a full ticket store.
    pub fn issue(
        &self,
        binding: Binding,
        now: DateTime<Utc>,
        deadline: DateTime<Utc>,
    ) -> Result<Issued, Unavailable> {
        let expires_at = (now + LIFETIME).min(deadline);
        if now >= expires_at {
            return Err(Unavailable);
        }
        let mut bytes = [0; TOKEN_BYTES];
        getrandom::fill(&mut bytes).map_err(|_| Unavailable)?;
        let token = TicketToken::from_random(bytes);
        let hash = token.hash();
        let mut held = self.held();
        held.retain(|_, pending| now < pending.expires_at);
        if held.len() >= MAX_PENDING {
            return Err(Unavailable);
        }
        if held.contains_key(&hash) {
            return Err(Unavailable);
        }
        held.insert(
            hash,
            Pending {
                binding,
                expires_at,
            },
        );
        Ok(Issued { token, expires_at })
    }

    pub(super) fn discard(&self, hash: TicketHash) {
        self.held().remove(&hash);
    }

    /// Burn the ticket before checking the address or path. The authorization callback
    /// runs without holding the ticket lock, and must recheck the exact lease, generation,
    /// enrolled node and token with the current account state before any upgrade.
    ///
    /// # Errors
    ///
    /// Returns the same refusal for every invalid ticket or binding.
    pub async fn redeem(
        &self,
        presented: Presented<'_>,
        clock: &dyn Clock,
        authorized: impl AsyncFnOnce(Binding) -> bool,
    ) -> Result<Binding, Refused> {
        let hash = hash_of(presented.token).ok_or(Refused)?;
        let pending = self.held().remove(&hash).ok_or(Refused)?;
        if clock.now() >= pending.expires_at
            || pending.binding.client != presented.client
            || presented.path != PATH
            || !authorized(pending.binding).await
            || clock.now() >= pending.expires_at
        {
            return Err(Refused);
        }
        Ok(pending.binding)
    }
}

#[cfg(test)]
mod tests;
