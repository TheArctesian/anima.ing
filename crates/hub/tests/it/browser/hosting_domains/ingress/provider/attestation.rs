//! Synthetic provider evidence for the H184 model. An attestation is what an independent verifier
//! outside the Hub states about one provider credential. It names the credential by its provider ID
//! and never holds a secret. The provider, its IDs and its permission names are inventions of the
//! model: no provider was called and no provider documentation was read.

use std::fmt::Write as _;

use chrono::{DateTime, TimeDelta, Utc};
use ring::{
    hmac,
    signature::{Ed25519KeyPair, KeyPair as _},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub(super) const ACCOUNT: &str = "account-7";
pub(super) const ZONE_ID: &str = "zone-41";
pub(super) const ZONE_READ: &str = "zone.read";
pub(super) const DNS_READ: &str = "dns_records.read";
pub(super) const DNS_EDIT: &str = "dns_records.edit";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Effect {
    Allow,
    Deny,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Resource {
    /// One zone, by its provider ID.
    Zone(String),
    /// Each zone of one provider account, also zones that the account adds later.
    AccountZones(String),
    /// Each resource that the provider user can reach.
    Everything,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Statement {
    pub effect: Effect,
    pub permissions: Vec<String>,
    pub resources: Vec<Resource>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Token {
    pub id: String,
    pub active: bool,
    pub not_before: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Zone {
    pub id: String,
    pub name: String,
    pub account: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Connector {
    pub id: String,
    pub account: String,
}

/// The statement of the verifier. Each member that can be absent is a part of the evidence.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Attestation {
    pub challenge: Uuid,
    pub revision: i32,
    pub observed_at: DateTime<Utc>,
    pub account: Option<String>,
    pub token: Option<Token>,
    /// The keyed hash of the credential under the challenge: it names the bytes that the Hub
    /// sealed without carrying them.
    pub credential: Option<String>,
    pub policy: Option<Vec<Statement>>,
    pub zone: Option<Zone>,
    pub connector: Option<Connector>,
    /// The verifier also read the zone with the credential, and the read succeeded.
    pub zone_read: bool,
}

impl Attestation {
    /// A complete statement about a read-only credential for exactly one zone.
    pub fn narrow(challenge: Uuid, revision: i32, zone: &str, observed_at: DateTime<Utc>) -> Self {
        Self {
            challenge,
            revision,
            observed_at,
            account: Some(ACCOUNT.into()),
            token: Some(Token {
                id: format!("token-{revision}"),
                active: true,
                not_before: None,
                expires_at: Some(observed_at + TimeDelta::days(30)),
            }),
            credential: None,
            policy: Some(vec![allow(
                &[ZONE_READ, DNS_READ],
                Resource::Zone(ZONE_ID.into()),
            )]),
            zone: Some(Zone {
                id: ZONE_ID.into(),
                name: zone.into(),
                account: ACCOUNT.into(),
            }),
            connector: None,
            zone_read: true,
        }
    }

    /// The same statement with one connector of the zone's account.
    pub fn with_connector(mut self) -> Self {
        self.connector = Some(Connector {
            id: "tunnel-3".into(),
            account: ACCOUNT.into(),
        });
        self
    }
}

pub(super) fn allow(permissions: &[&str], resource: Resource) -> Statement {
    Statement {
        effect: Effect::Allow,
        permissions: permissions.iter().map(|&name| name.to_owned()).collect(),
        resources: vec![resource],
    }
}

/// The binding of one credential to one challenge: HMAC-SHA-256 keyed by the challenge.
pub(super) fn bind(challenge: Uuid, secret: &str) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, challenge.as_bytes());
    hex(hmac::sign(&key, secret.as_bytes()).as_ref())
}

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

/// The signed body of an attestation and the ID of the verifier key.
#[derive(Clone)]
pub(super) struct Signed {
    pub body: Vec<u8>,
    pub signature: Vec<u8>,
    pub key: String,
}

/// The independent verifier. Its signing key, and in a real deployment the provider credential
/// that reads the token policy, stay here. The Hub side of the model gets only the public key.
pub(super) struct Verifier {
    id: String,
    key: Ed25519KeyPair,
}

impl Verifier {
    pub fn new(id: &str) -> Self {
        let pkcs8 = Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).unwrap();
        Self {
            id: id.into(),
            key: Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap(),
        }
    }

    pub fn public(&self) -> (String, Vec<u8>) {
        (self.id.clone(), self.key.public_key().as_ref().to_vec())
    }

    pub fn sign(&self, attestation: &Attestation) -> Signed {
        self.sign_body(serde_json::to_vec(attestation).unwrap())
    }

    pub fn sign_body(&self, body: Vec<u8>) -> Signed {
        Signed {
            signature: self.key.sign(&body).as_ref().to_vec(),
            body,
            key: self.id.clone(),
        }
    }
}
