//! The ACME flow of one certificate (RFC 8555; Section 12.5, SF-228, task H22): the order, the
//! challenge `DNS-01` (R-NEW-odhost44), the finalisation and the download, behind [`Authority`].
//!
//! [`Acme`] is the [`Issuer`] of a hub with an ACME account and a DNS zone. It writes the `TXT`
//! record of the challenge through [`DnsZone`], waits until DNS shows it, tells the authority,
//! and removes the record after the order, also when the order fails. A record that it could not
//! remove waits in a short list and is removed before the next order; when the list is full, no
//! new order starts. The real authority is [`super::authority::HttpAuthority`]; tests give doubles.

use std::{sync::Mutex, time::Duration};

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use super::{
    IssueError, Issued, Issuer,
    dns01::{DnsZone, RecordId, ZoneError, challenge_name, in_zone, txt_value},
};
use crate::{
    fleet::credentials::Secret,
    work::routes::{names::RouteName, proof::Resolver},
};

/// The records that could not be removed, at most; then no new order starts.
const LEFT_MAX: usize = 8;

/// An order that the authority opened, with its challenge `DNS-01`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    /// The address of the order at the authority.
    pub url: String,
    /// The address of the challenge, which the flow calls when the record is in place.
    pub challenge: String,
    /// The address that takes the request of the certificate.
    pub finalize: String,
    /// The token of the challenge and the thumbprint of the account key. Not a secret: its
    /// digest is in public DNS.
    pub key_authorization: String,
}

/// The state of an order (RFC 8555, Section 7.1.6), in the order an order goes through them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OrderState {
    Pending,
    Ready,
    Processing,
    Valid,
    /// The authority refused a challenge or the request; the order ends.
    Invalid,
}

/// The certificate that the authority gave for a valid order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Downloaded {
    pub chain_pem: String,
    pub not_after: DateTime<Utc>,
}

/// An ACME authority, through the account of the hub. Each error holds no answer of the
/// authority (LOG-007).
#[async_trait]
pub trait Authority: Send + Sync {
    /// Opens an order for one name; the authority gives its challenge `DNS-01`.
    async fn order(&self, name: &RouteName) -> Result<Order, IssueError>;
    /// Tells the authority that the record of the challenge is in place.
    async fn answered(&self, order: &Order) -> Result<(), IssueError>;
    async fn state(&self, order: &Order) -> Result<OrderState, IssueError>;
    /// Makes a new private key, sends the request of a certificate for `name` signed with it and
    /// returns the key.
    async fn finalise(&self, order: &Order, name: &RouteName) -> Result<Secret, IssueError>;
    /// The chain of the valid order, whose first certificate must name `name`.
    async fn download(&self, order: &Order, name: &RouteName) -> Result<Downloaded, IssueError>;
}

/// How many times, and how far apart, the flow reads something that changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Polling {
    pub tries: u32,
    pub pause: Duration,
}

/// The two waits of the flow: for the record in DNS, and for the order at the authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Waits {
    pub dns: Polling,
    pub order: Polling,
}

impl Waits {
    /// The waits of the hub: up to three minutes for DNS, one minute for each state of the order.
    pub const HUB: Self = Self {
        dns: Polling {
            tries: 36,
            pause: Duration::from_secs(5),
        },
        order: Polling {
            tries: 30,
            pause: Duration::from_secs(2),
        },
    };
}

/// The issuer that runs the ACME flow against an [`Authority`] and a [`DnsZone`].
pub struct Acme<A> {
    pub authority: A,
    zone: Box<dyn DnsZone>,
    resolver: Box<dyn Resolver>,
    waits: Waits,
    left: Mutex<Vec<RecordId>>,
}

#[async_trait]
impl<A: Authority> Issuer for Acme<A> {
    /// Refuses a name outside the zone before it asks the authority. The record of the
    /// challenge is removed after the order, also when the order fails.
    async fn issue(&self, name: &RouteName) -> Result<Issued, IssueError> {
        if !in_zone(name, self.zone.domain()) {
            return Err(IssueError::OutsideZone);
        }
        self.remove_left().await?;
        let order = self.authority.order(name).await?;
        let record = challenge_name(name);
        let value = txt_value(&order.key_authorization);
        let written = self.zone.put_txt(&record, &value).await;
        let id = written.map_err(zone_failed)?;
        let issued = self.complete(&order, name, (&record, &value)).await;
        self.remove(id).await;
        issued
    }
}

impl<A: Authority> Acme<A> {
    #[must_use]
    pub fn new(
        authority: A,
        zone: Box<dyn DnsZone>,
        resolver: Box<dyn Resolver>,
        waits: Waits,
    ) -> Self {
        Self {
            authority,
            zone,
            resolver,
            waits,
            left: Mutex::new(Vec::new()),
        }
    }

    /// How many records of challenges wait to be removed.
    #[must_use]
    pub fn left(&self) -> usize {
        self.lock_left().len()
    }

    async fn complete(
        &self,
        order: &Order,
        name: &RouteName,
        (record, value): (&str, &str),
    ) -> Result<Issued, IssueError> {
        self.propagated(record, value).await?;
        self.authority.answered(order).await?;
        self.reach(order, OrderState::Ready).await?;
        let key_pem = self.authority.finalise(order, name).await?;
        self.reach(order, OrderState::Valid).await?;
        let downloaded = self.authority.download(order, name).await?;
        Ok(Issued {
            chain_pem: downloaded.chain_pem,
            key_pem,
            not_after: downloaded.not_after,
        })
    }

    /// Reads DNS until the record holds `value`: `NotPropagated` when the tries end first. A
    /// failed read counts as a try.
    async fn propagated(&self, record: &str, value: &str) -> Result<(), IssueError> {
        for _ in 0..self.waits.dns.tries {
            let shown = match self.resolver.txt(record).await {
                Ok(texts) => texts.iter().any(|text| text.trim() == value),
                Err(_) => false,
            };
            if shown {
                return Ok(());
            }
            tokio::time::sleep(self.waits.dns.pause).await;
        }
        Err(IssueError::NotPropagated)
    }

    /// Reads the state until the order is at `goal` or past it: `Refused` when it is invalid,
    /// `Unavailable` when the tries end first.
    async fn reach(&self, order: &Order, goal: OrderState) -> Result<(), IssueError> {
        for _ in 0..self.waits.order.tries {
            match self.authority.state(order).await? {
                OrderState::Invalid => return Err(IssueError::Refused),
                state if state >= goal => return Ok(()),
                _ => tokio::time::sleep(self.waits.order.pause).await,
            }
        }
        Err(IssueError::Unavailable)
    }

    /// Removes the record; one that stays goes to the list for the next order.
    async fn remove(&self, id: RecordId) {
        if self.zone.remove(&id).await.is_err() {
            self.lock_left().push(id);
        }
    }

    /// Tries again each record that stayed. `Unavailable` when the list is still full.
    async fn remove_left(&self) -> Result<(), IssueError> {
        let waiting = std::mem::take(&mut *self.lock_left());
        for id in waiting {
            self.remove(id).await;
        }
        if self.left() >= LEFT_MAX {
            return Err(IssueError::Unavailable);
        }
        Ok(())
    }

    fn lock_left(&self) -> std::sync::MutexGuard<'_, Vec<RecordId>> {
        self.left
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

const fn zone_failed(error: ZoneError) -> IssueError {
    match error {
        ZoneError::Unauthorised | ZoneError::Refused => IssueError::ZoneRefused,
        ZoneError::Unavailable | ZoneError::Unreadable => IssueError::Unavailable,
    }
}
