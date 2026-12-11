//! The ACME flow of one certificate (RFC 8555; Section 12.5, SF-228, task H22): the order, the
//! challenge `DNS-01` (R-NEW-odhost44), the finalisation and the download, behind [`Authority`].
//!
//! [`Acme`] is the [`Issuer`] of a hub with an ACME account and a DNS zone. It finds where the
//! `TXT` record of the challenge goes ([`Placement`]: in the zone of the names, or at the target
//! of the `CNAME` of the challenge in a zone that only this hub writes, R-NEW-h22poolzone), writes
//! it through [`DnsZone`], waits until DNS shows it, tells the authority, and removes the record
//! after the order, also when the order fails. Each record that the hub wrote is kept in
//! [`PendingRemovals`] until the zone removed it, so a record that a restart or a failed removal
//! left behind is removed before the next order; when too many wait, no new order starts. The
//! real authority is [`super::authority::HttpAuthority`]; tests give doubles.

use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use super::{
    IssueError, Issued, Issuer,
    dns01::{
        DnsZone, Placement, RecordId, ZoneError, challenge_name, delegated_target, in_zone,
        txt_value,
    },
    removals::PendingRemovals,
};
use crate::{
    fleet::credentials::Secret,
    work::routes::{names::RouteName, proof::Resolver},
};

/// The records that wait for removal, at most; then no new order starts.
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
    /// The chain of the valid order, whose first certificate must name `name`, hold the public
    /// part of `key` (the key that [`Authority::finalise`] gave), be valid now and be no authority.
    async fn download(
        &self,
        order: &Order,
        name: &RouteName,
        key: &Secret,
    ) -> Result<Downloaded, IssueError>;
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

/// Where the flow writes the records of its challenges.
pub struct ChallengeZone {
    pub zone: Box<dyn DnsZone>,
    pub placement: Placement,
    pub removals: Box<dyn PendingRemovals>,
}

/// The issuer that runs the ACME flow against an [`Authority`] and a [`DnsZone`].
pub struct Acme<A> {
    pub authority: A,
    challenges: ChallengeZone,
    resolver: Box<dyn Resolver>,
    waits: Waits,
}

#[async_trait]
impl<A: Authority> Issuer for Acme<A> {
    /// Refuses a name whose record of the challenge the hub may not write before it asks the
    /// authority. The record is removed after the order, also when the order fails.
    async fn issue(&self, name: &RouteName) -> Result<Issued, IssueError> {
        let record = self.record_of(name).await?;
        self.remove_waiting().await?;
        let order = self.authority.order(name).await?;
        let value = txt_value(&order.key_authorization);
        let id = self.write(&record, &value).await?;
        let issued = self.complete(&order, name, (&record, &value)).await;
        self.remove(&id).await;
        issued
    }
}

impl<A: Authority> Acme<A> {
    #[must_use]
    pub fn new(
        authority: A,
        challenges: ChallengeZone,
        resolver: Box<dyn Resolver>,
        waits: Waits,
    ) -> Self {
        Self {
            authority,
            challenges,
            resolver,
            waits,
        }
    }

    /// The name of the record of the challenge of `name` in the zone: `OutsideZone` for a name
    /// outside the zone of the names, `NotDelegated` for a `CNAME` that is missing or points
    /// outside the zone of the challenges.
    async fn record_of(&self, name: &RouteName) -> Result<String, IssueError> {
        let domain = self.challenges.zone.domain();
        match self.challenges.placement {
            Placement::InZone if in_zone(name, domain) => Ok(challenge_name(name)),
            Placement::InZone => Err(IssueError::OutsideZone),
            Placement::Delegated => {
                let target = self.resolver.cname(&challenge_name(name)).await;
                let target = target.map_err(|_| IssueError::NotDelegated)?;
                target
                    .and_then(|target| delegated_target(&target, domain))
                    .ok_or(IssueError::NotDelegated)
            }
        }
    }

    /// Writes the record and keeps it for removal. When the zone gave no answer, the record may
    /// still be there: the flow looks for it by name and value and removes it.
    async fn write(&self, record: &str, value: &str) -> Result<RecordId, IssueError> {
        match self.challenges.zone.put_txt(record, value).await {
            Ok(id) => {
                if let Err(error) = self.challenges.removals.keep(&id).await {
                    self.remove(&id).await;
                    return Err(error);
                }
                Ok(id)
            }
            Err(error @ (ZoneError::Unavailable | ZoneError::Unreadable)) => {
                self.remove_unanswered(record, value).await;
                Err(zone_failed(error))
            }
            Err(error) => Err(zone_failed(error)),
        }
    }

    /// Removes each record `record` with `value` that a write with no answer may have made.
    async fn remove_unanswered(&self, record: &str, value: &str) {
        let Ok(found) = self.challenges.zone.find_txt(record, value).await else {
            return;
        };
        for id in found {
            if self.challenges.removals.keep(&id).await.is_ok() {
                self.remove(&id).await;
            }
        }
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
        let downloaded = self.authority.download(order, name, &key_pem).await?;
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

    /// Removes the record and forgets it; one that stays waits for the next order.
    async fn remove(&self, id: &RecordId) {
        if self.challenges.zone.remove(id).await.is_ok() {
            // A row that stays is removed again at the next order, where the zone answers a
            // record that is gone with a success; nothing is lost.
            let _ = self.challenges.removals.forget(id).await;
        }
    }

    /// Tries again each record that waits. `Unavailable` when still too many wait.
    async fn remove_waiting(&self) -> Result<(), IssueError> {
        for id in self.challenges.removals.waiting().await? {
            self.remove(&id).await;
        }
        if self.challenges.removals.waiting().await?.len() >= LEFT_MAX {
            return Err(IssueError::Unavailable);
        }
        Ok(())
    }
}

const fn zone_failed(error: ZoneError) -> IssueError {
    match error {
        ZoneError::Unauthorised | ZoneError::Refused => IssueError::ZoneRefused,
        ZoneError::Unavailable | ZoneError::Unreadable => IssueError::Unavailable,
    }
}
