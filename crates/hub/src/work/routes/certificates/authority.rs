//! The real ACME authority (RFC 8555), through the account of the hub (Section 12.5, task H22):
//! the directory from the configuration, the account of [`super::account`], the signed requests
//! of [`super::jws`] and the answers read by [`super::wire`]. Each address that the authority
//! gives must be on the host of the directory; each request goes only to a public address (see
//! [`super::egress`]). I/O edge; nothing here logs, and no error holds an answer of the authority (LOG-007).

use std::sync::{Arc, Mutex, PoisonError};

use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use rcgen::PublicKeyData as _;
use reqwest::{
    Method, Url,
    header::{ACCEPT, CONTENT_TYPE, HeaderMap, HeaderValue, LOCATION},
};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    IssueError,
    account::{self, Keeping},
    acme::{Authority, Downloaded, Order, OrderState},
    egress::{Egress, Reply, Request},
    jws::{AccountKey, Header, Signer, key_authorization},
    wire::{self, Directory, Unreadable},
};
use crate::{
    clock::Clock,
    fleet::{
        credentials::{Secret, Vault},
        targets::AddressPolicy,
    },
    work::routes::names::RouteName,
};

const REPLAY_NONCE: &str = "replay-nonce";

/// The directory, the account key and the account address, for one run of the hub.
struct Session {
    directory: Directory,
    key: AccountKey,
    kid: String,
}

/// The ACME authority of a hub. Holds its session and the next nonce; no lock is held across a
/// request.
pub struct HttpAuthority {
    directory: Url,
    db: PgPool,
    vault: Vault,
    clock: Arc<dyn Clock>,
    egress: Egress,
    session: Mutex<Option<Arc<Session>>>,
    nonce: Mutex<Option<String>>,
}

impl HttpAuthority {
    #[must_use]
    pub fn new(
        directory: Url,
        (db, vault): (PgPool, Vault),
        clock: Arc<dyn Clock>,
        policy: AddressPolicy,
    ) -> Self {
        Self::with_egress(directory, (db, vault), clock, Egress::new(policy))
    }

    pub(super) fn with_egress(
        directory: Url,
        (db, vault): (PgPool, Vault),
        clock: Arc<dyn Clock>,
        egress: Egress,
    ) -> Self {
        Self {
            directory,
            db,
            vault,
            clock,
            egress,
            session: Mutex::new(None),
            nonce: Mutex::new(None),
        }
    }

    /// The session of this run: read the directory, load or make the account key, and register
    /// the account when it has no address yet.
    async fn session(&self) -> Result<Arc<Session>, IssueError> {
        if let Some(session) = self
            .session
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
        {
            return Ok(session);
        }
        let reply = self.send(Method::GET, self.directory.clone(), None).await?;
        let directory = wire::directory(&accepted(&reply)?.body, &self.directory)?;
        let now = self.clock.now();
        let keeping = Keeping {
            db: &self.db,
            vault: &self.vault,
        };
        let stored = account::load(keeping, self.directory.as_str(), now).await?;
        let kid = match stored.url {
            Some(url) => url,
            None => self.register(&directory, &stored.key).await?,
        };
        let session = Arc::new(Session {
            directory,
            key: stored.key,
            kid,
        });
        *self.session.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::clone(&session));
        Ok(session)
    }

    /// Registers the account, at most once in each hour, and keeps its address.
    async fn register(
        &self,
        directory: &Directory,
        key: &AccountKey,
    ) -> Result<String, IssueError> {
        let now = self.clock.now();
        account::take_registration(&self.db, self.directory.as_str(), now).await?;
        let terms = json!({ "termsOfServiceAgreed": true });
        let signing = (key, Signer::Jwk, directory);
        let reply = self.post(signing, &directory.account, Some(&terms)).await?;
        let url = self.location(&reply)?;
        account::registered(&self.db, (self.directory.as_str(), url.as_str()), now).await?;
        Ok(url.into())
    }

    /// A signed request, with one new try when the authority refuses the nonce.
    async fn post(
        &self,
        (key, signer, directory): (&AccountKey, Signer<'_>, &Directory),
        url: &Url,
        payload: Option<&Value>,
    ) -> Result<Reply, IssueError> {
        for _ in 0..2 {
            let nonce = self.nonce(directory).await?;
            let header = Header {
                signer,
                nonce: &nonce,
                url: url.as_str(),
            };
            let body = key.sign(header, payload).map_err(|_| IssueError::Account)?;
            let reply = self.send(Method::POST, url.clone(), Some(body)).await?;
            if reply.status == 400 && wire::is_bad_nonce(&reply.body) {
                continue;
            }
            accepted(&reply)?;
            return Ok(reply);
        }
        Err(IssueError::Unavailable)
    }

    /// A signed request of the session.
    async fn post_session(&self, url: &Url, payload: Option<&Value>) -> Result<Reply, IssueError> {
        let session = self.session().await?;
        let signing = (&session.key, Signer::Kid(&session.kid), &session.directory);
        self.post(signing, url, payload).await
    }

    /// The nonce that the last answer gave, or a new one from the directory.
    async fn nonce(&self, directory: &Directory) -> Result<String, IssueError> {
        let kept = self
            .nonce
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(nonce) = kept {
            return Ok(nonce);
        }
        let reply = self
            .send(Method::HEAD, directory.nonce.clone(), None)
            .await?;
        self.nonce
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
            .filter(|_| (200..300).contains(&reply.status))
            .ok_or(IssueError::Unavailable)
    }

    /// Sends one request and keeps the nonce of its answer.
    async fn send(
        &self,
        method: Method,
        url: Url,
        body: Option<Vec<u8>>,
    ) -> Result<Reply, IssueError> {
        let mut headers = HeaderMap::new();
        if body.is_some() {
            headers.insert(
                CONTENT_TYPE,
                HeaderValue::from_static("application/jose+json"),
            );
        }
        headers.insert(
            ACCEPT,
            HeaderValue::from_static("application/pem-certificate-chain, application/json"),
        );
        let request = Request {
            method,
            url,
            headers,
            body,
        };
        let reply = self
            .egress
            .send(request)
            .await
            .map_err(|_| IssueError::Unavailable)?;
        let nonce = reply
            .headers
            .get(REPLAY_NONCE)
            .and_then(|value| value.to_str().ok())
            .filter(|nonce| valid_nonce(nonce));
        if let Some(nonce) = nonce {
            *self.nonce.lock().unwrap_or_else(PoisonError::into_inner) = Some(nonce.to_owned());
        }
        Ok(reply)
    }

    fn location(&self, reply: &Reply) -> Result<Url, IssueError> {
        let text = reply
            .headers
            .get(LOCATION)
            .and_then(|value| value.to_str().ok());
        Ok(wire::address(text.ok_or(Unreadable)?, &self.directory)?)
    }

    fn address(&self, text: &str) -> Result<Url, IssueError> {
        Ok(wire::address(text, &self.directory)?)
    }
}

#[async_trait]
impl Authority for HttpAuthority {
    async fn order(&self, name: &RouteName) -> Result<Order, IssueError> {
        let session = self.session().await?;
        let identifiers = json!({ "identifiers": [{ "type": "dns", "value": name.as_str() }] });
        let new_order = session.directory.order.clone();
        let reply = self.post_session(&new_order, Some(&identifiers)).await?;
        let url = self.location(&reply)?;
        let body = wire::order(&reply.body, &self.directory)?;
        let authorization = self.post_session(&body.authorization, None).await?;
        let challenge = wire::dns_challenge(&authorization.body, &self.directory)?;
        Ok(Order {
            url: url.into(),
            challenge: challenge.url.into(),
            finalize: body.finalize.into(),
            key_authorization: key_authorization(&challenge.token, &session.key.thumbprint()),
        })
    }

    async fn answered(&self, order: &Order) -> Result<(), IssueError> {
        let url = self.address(&order.challenge)?;
        self.post_session(&url, Some(&json!({}))).await.map(|_| ())
    }

    async fn state(&self, order: &Order) -> Result<OrderState, IssueError> {
        let url = self.address(&order.url)?;
        let reply = self.post_session(&url, None).await?;
        Ok(wire::order(&reply.body, &self.directory)?.status)
    }

    async fn finalise(&self, order: &Order, name: &RouteName) -> Result<Secret, IssueError> {
        let url = self.address(&order.finalize)?;
        let key = rcgen::KeyPair::generate().map_err(|_| IssueError::Refused)?;
        let mut params = rcgen::CertificateParams::new(vec![name.as_str().to_owned()])
            .map_err(|_| IssueError::Refused)?;
        // The name is only in the alternative names: rcgen gives a common name of its own,
        // which an authority reads as one more name that is not in the order.
        params.distinguished_name = rcgen::DistinguishedName::new();
        let request = params
            .serialize_request(&key)
            .map_err(|_| IssueError::Refused)?;
        let csr = json!({ "csr": URL_SAFE_NO_PAD.encode(request.der()) });
        self.post_session(&url, Some(&csr)).await?;
        Ok(Secret::from(key.serialize_pem()))
    }

    async fn download(
        &self,
        order: &Order,
        name: &RouteName,
        key: &Secret,
    ) -> Result<Downloaded, IssueError> {
        let url = self.address(&order.url)?;
        let reply = self.post_session(&url, None).await?;
        let certificate = wire::order(&reply.body, &self.directory)?
            .certificate
            .ok_or(Unreadable)?;
        let reply = self.post_session(&certificate, None).await?;
        let chain_pem = String::from_utf8(reply.body).map_err(|_| Unreadable)?;
        let key = std::str::from_utf8(key.expose())
            .ok()
            .and_then(|pem| rcgen::KeyPair::from_pem(pem).ok())
            .ok_or(IssueError::Refused)?;
        let not_after = wire::not_after(&chain_pem, name, key.der_bytes(), self.clock.now())?;
        Ok(Downloaded {
            chain_pem,
            not_after,
        })
    }
}

impl From<Unreadable> for IssueError {
    fn from(_: Unreadable) -> Self {
        Self::Unavailable
    }
}

/// A success, or the error of a refusal: `Unavailable` for a limit or a fault of the
/// authority, `Refused` for each other refusal.
fn accepted(reply: &Reply) -> Result<&Reply, IssueError> {
    match reply.status {
        200..=299 => Ok(reply),
        429 | 500..=599 => Err(IssueError::Unavailable),
        _ => Err(IssueError::Refused),
    }
}

/// A nonce is base64url (RFC 8555 Section 6.5.1); anything else is not sent back.
fn valid_nonce(nonce: &str) -> bool {
    (1..=256).contains(&nonce.len())
        && nonce
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}
