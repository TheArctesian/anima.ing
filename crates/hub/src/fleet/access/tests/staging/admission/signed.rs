//! Typed synthetic messages only. No wire format or production key policy.
use super::{Identity, Uuid, operator};
use ring::signature::{ED25519, Ed25519KeyPair, KeyPair as _, UnparsedPublicKey};

#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow, serde::Serialize)]
pub(super) struct Subject {
    pub hub: Uuid,
    pub device: Uuid,
    pub enrollment: Uuid,
    pub epoch: Uuid,
    pub generation: i32,
}

#[derive(Clone, serde::Serialize)]
pub(super) struct Challenge {
    pub operation: Uuid,
    pub nonce: [u8; 32],
    pub subject: Subject,
    pub operator: String,
    pub browser: Uuid,
    pub hub_key: Vec<u8>,
    pub owner: Vec<u8>,
    pub issued: i32,
}

impl Challenge {
    pub fn new(subject: Subject, browser: &Identity, tick: i32, keys: &Keys) -> Self {
        let mut nonce = [0; 32];
        getrandom::fill(&mut nonce).unwrap();
        Self {
            operation: Uuid::now_v7(),
            nonce,
            subject,
            operator: operator().id.to_string(),
            browser: browser.token(),
            hub_key: keys.hub.public_key().as_ref().to_vec(),
            owner: keys.owner.public_key().as_ref().to_vec(),
            issued: tick,
        }
    }

    pub fn transcript(&self) -> Vec<u8> {
        let action = if self.subject.generation == 0 {
            "pair"
        } else {
            "replace"
        };
        serde_json::to_vec(&("test-owner-pairing/1", action, self, self.issued + 300)).unwrap()
    }
}

pub(super) struct Keys {
    pub hub: Ed25519KeyPair,
    pub owner: Ed25519KeyPair,
}

impl Keys {
    pub fn ephemeral() -> Self {
        Self {
            hub: key(),
            owner: key(),
        }
    }

    // The two public fingerprints were compared independently in this model.
    pub fn accept(&self, p: Challenge) -> Signed {
        let bytes = p.transcript();
        let hub = self.hub.sign(&bytes);
        assert!(verifies(&p.hub_key, &bytes, hub.as_ref()));
        assert_eq!(p.owner, self.owner.public_key().as_ref());
        let proof = self.owner.sign(&bytes).as_ref().to_vec();
        Signed { proposal: p, proof }
    }
}

pub(super) fn key() -> Ed25519KeyPair {
    let seed = ring::rand::SystemRandom::new();
    Ed25519KeyPair::from_pkcs8(Ed25519KeyPair::generate_pkcs8(&seed).unwrap().as_ref()).unwrap()
}

fn verifies(key: &[u8], message: &[u8], proof: &[u8]) -> bool {
    UnparsedPublicKey::new(&ED25519, key)
        .verify(message, proof)
        .is_ok()
}

#[derive(Clone)]
pub(super) struct Signed {
    pub proposal: Challenge,
    pub proof: Vec<u8>,
}

impl Signed {
    pub fn valid(&self) -> bool {
        let p = &self.proposal;
        verifies(&p.owner, &p.transcript(), &self.proof)
    }
}
