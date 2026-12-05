//! The ACME flow of one certificate (RFC 8555; Section 12.5, SF-228, task H22): the order, the
//! challenge `TLS-ALPN-01` (RFC 8737), the finalisation and the download, behind [`Authority`].
//!
//! [`Acme`] is the [`Issuer`] of a hub with an ACME account. No real [`Authority`] is built: it
//! needs a domain, its DNS and an ACME account from the operator (Section 12.9, OD-HOST-44), and
//! the tests give a double. The answer of a challenge waits in [`Answers`] for the proxy, which
//! answers the authority on its listener; the hub opens no listener for it.

use std::{collections::HashMap, sync::Arc, sync::Mutex, time::Duration};

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use super::{IssueError, Issued, Issuer};
use crate::{fleet::credentials::Secret, work::routes::names::RouteName};

/// The answer of `TLS-ALPN-01`: the SHA-256 digest of the key authorization, which the
/// certificate of the challenge carries in its extension `acmeIdentifier` (RFC 8737). It is not
/// a secret: the authority asks for it in the open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer(pub [u8; 32]);

/// An order that the authority opened, with the answer of its challenge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    /// The address of the order at the authority.
    pub url: String,
    pub answer: Answer,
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
    /// Opens an order for one name; the authority gives its challenge `TLS-ALPN-01`.
    async fn order(&self, name: &RouteName) -> Result<Order, IssueError>;
    /// Tells the authority that the answer of the challenge is in place.
    async fn answered(&self, order: &Order) -> Result<(), IssueError>;
    async fn state(&self, order: &Order) -> Result<OrderState, IssueError>;
    /// Makes a new private key, sends the request of a certificate for `name` signed with it and
    /// returns the key.
    async fn finalise(&self, order: &Order, name: &RouteName) -> Result<Secret, IssueError>;
    async fn download(&self, order: &Order) -> Result<Downloaded, IssueError>;
}

/// How many times, and how far apart, the flow reads the state of an order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Polling {
    pub tries: u32,
    pub pause: Duration,
}

/// The answers of the challenges in progress, by name, for the proxy.
#[derive(Debug, Default)]
pub struct Answers(Mutex<HashMap<String, Answer>>);

impl Answers {
    /// The answer for `name` while its order waits for the authority.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<Answer> {
        self.lock().get(name).copied()
    }

    fn put(&self, name: &RouteName, answer: Answer) {
        self.lock().insert(name.as_str().to_owned(), answer);
    }

    fn remove(&self, name: &RouteName) {
        self.lock().remove(name.as_str());
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Answer>> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// The issuer that runs the ACME flow against an [`Authority`].
pub struct Acme<A> {
    pub authority: A,
    pub answers: Arc<Answers>,
    pub polling: Polling,
}

#[async_trait]
impl<A: Authority> Issuer for Acme<A> {
    /// The answer stays in [`Answers`] only while the order runs, also when it fails.
    async fn issue(&self, name: &RouteName) -> Result<Issued, IssueError> {
        let order = self.authority.order(name).await?;
        self.answers.put(name, order.answer);
        let issued = self.complete(&order, name).await;
        self.answers.remove(name);
        issued
    }
}

impl<A: Authority> Acme<A> {
    async fn complete(&self, order: &Order, name: &RouteName) -> Result<Issued, IssueError> {
        self.authority.answered(order).await?;
        self.reach(order, OrderState::Ready).await?;
        let key_pem = self.authority.finalise(order, name).await?;
        self.reach(order, OrderState::Valid).await?;
        let downloaded = self.authority.download(order).await?;
        Ok(Issued {
            chain_pem: downloaded.chain_pem,
            key_pem,
            not_after: downloaded.not_after,
        })
    }

    /// Reads the state until the order is at `goal` or past it: `Refused` when it is invalid,
    /// `Unavailable` when the tries end first.
    async fn reach(&self, order: &Order, goal: OrderState) -> Result<(), IssueError> {
        for _ in 0..self.polling.tries {
            match self.authority.state(order).await? {
                OrderState::Invalid => return Err(IssueError::Refused),
                state if state >= goal => return Ok(()),
                _ => tokio::time::sleep(self.polling.pause).await,
            }
        }
        Err(IssueError::Unavailable)
    }
}
