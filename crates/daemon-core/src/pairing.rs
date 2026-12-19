//! Two-sided verification for self-hosted source owners. No enrollment route,
//! key store, transport or build authority. All values here are local inputs.
use ring::signature::{ED25519, UnparsedPublicKey};
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

pub type Key = [u8; 32];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Pair,
    Replace,
    /// Cooperative withdrawal needs the current owner key. Before activation,
    /// provide independent immediate administrative suspension for lost keys
    /// or an unavailable owner. Uncertainty must withhold all existing evidence.
    Withdraw,
}

/// Current subject, including the exact predecessor, from protected storage.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Subject {
    pub hub: Uuid,
    pub device: Uuid,
    pub enrollment: Uuid,
    pub epoch: Uuid,
    pub generation: i32,
    pub previous: Option<Key>,
}

/// Independent trust anchors and authenticated session bindings. These inputs
/// must come from the respective authorities, never from an incoming proof.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Sessions {
    pub operator: Uuid,
    pub browser: Uuid,
    pub administrator: Uuid,
    pub hub_key: Key,
    pub administrator_key: Key,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Fingerprints {
    pub hub: [u8; 32],
    pub owner: [u8; 32],
}

impl Fingerprints {
    #[must_use]
    pub fn of(hub: Key, owner: Key) -> Self {
        Self {
            hub: Sha256::digest(hub).into(),
            owner: Sha256::digest(owner).into(),
        }
    }
}

#[derive(Clone)]
pub struct Challenge {
    pub operation: Uuid,
    pub nonce: [u8; 32],
    pub subject: Subject,
    pub sessions: Sessions,
    pub action: Action,
    pub owner: Key,
    pub issued: i64,
}

#[derive(Clone)]
pub struct Confirmation {
    pub compared: Fingerprints,
    pub signature: [u8; 64],
}

#[derive(Clone)]
pub struct Proof {
    pub hub: Confirmation,
    pub machine: Confirmation,
    pub possession: [u8; 64],
}

#[derive(Clone, Copy)]
pub enum Role {
    Hub,
    Administrator,
    Owner,
}

/// Live eligibility must be supplied after waiting for locks. Loss or
/// uncertainty on either side means no current authority.
pub struct Current {
    pub subject: Subject,
    pub sessions: Sessions,
    pub valid_until: i64,
    pub pending_digest: [u8; 32],
}

impl Challenge {
    /// Domain-separated commitment over fixed-width fields. No bearer tokens,
    /// private keys or one-use codes are passed to a signer.
    #[must_use]
    pub fn digest(&self) -> [u8; 32] {
        let s = self.subject;
        let auth = self.sessions;
        let mut hash = Sha256::new();
        hash.update(b"anima/source-owner/pairing/1");
        hash.update([match self.action {
            Action::Pair => 1,
            Action::Replace => 2,
            Action::Withdraw => 3,
        }]);
        for id in [
            self.operation,
            s.hub,
            s.device,
            s.enrollment,
            s.epoch,
            auth.operator,
            auth.browser,
            auth.administrator,
        ] {
            hash.update(id.as_bytes());
        }
        hash.update(self.nonce);
        hash.update(self.issued.to_be_bytes());
        hash.update(s.generation.to_be_bytes());
        hash.update([u8::from(s.previous.is_some())]);
        hash.update(s.previous.unwrap_or_default());
        hash.update(auth.hub_key);
        hash.update(auth.administrator_key);
        hash.update(self.owner);
        hash.finalize().into()
    }

    #[must_use]
    pub fn message(&self, role: Role, seen: Fingerprints) -> [u8; 32] {
        let tag: &[u8] = match role {
            Role::Hub => b"hub-confirm",
            Role::Administrator => b"admin-confirm",
            Role::Owner => b"owner-possession",
        };
        Sha256::new()
            .chain_update(tag)
            .chain_update(self.digest())
            .chain_update(seen.hub)
            .chain_update(seen.owner)
            .finalize()
            .into()
    }

    /// Check before consuming a fresh browser factor. The caller must reject
    /// retired keys and commit factor, unique operation and transition together.
    #[must_use]
    pub fn matches(&self, current: Option<&Current>, proof: &Proof, now: i64) -> bool {
        let Some(live) = current else {
            return false;
        };
        if self.subject != live.subject
            || self.sessions != live.sessions
            || self.digest() != live.pending_digest
            || now >= live.valid_until
            || !now
                .checked_sub(self.issued)
                .is_some_and(|age| (0..300).contains(&age))
            || !self.valid_subject()
        {
            return false;
        }
        let auth = live.sessions;
        let expected = Fingerprints::of(auth.hub_key, self.owner);
        proof.hub.compared == expected
            && proof.machine.compared == expected
            && verify(
                auth.hub_key,
                self.message(Role::Hub, expected),
                &proof.hub.signature,
            )
            && verify(
                auth.administrator_key,
                self.message(Role::Administrator, expected),
                &proof.machine.signature,
            )
            && verify(
                self.owner,
                self.message(Role::Owner, expected),
                &proof.possession,
            )
    }

    fn valid_subject(&self) -> bool {
        let auth = self.sessions;
        let s = self.subject;
        let ids = [
            self.operation,
            s.hub,
            s.device,
            s.enrollment,
            s.epoch,
            auth.operator,
            auth.browser,
            auth.administrator,
        ];
        if ids.iter().any(Uuid::is_nil)
            || self.nonce == [0; 32]
            || auth.browser == auth.administrator
            || auth.hub_key == auth.administrator_key
            || [auth.hub_key, auth.administrator_key, self.owner].contains(&[0; 32])
            || [auth.hub_key, auth.administrator_key].contains(&self.owner)
            || s.previous
                .is_some_and(|key| [[0; 32], auth.hub_key, auth.administrator_key].contains(&key))
        {
            return false;
        }
        match (self.action, s.previous) {
            (Action::Pair, None) => s.generation == 0,
            (Action::Replace, Some(old)) => s.generation > 0 && old != self.owner,
            (Action::Withdraw, Some(old)) => s.generation > 0 && old == self.owner,
            _ => false,
        }
    }
}

fn verify(key: Key, message: [u8; 32], signature: &[u8; 64]) -> bool {
    UnparsedPublicKey::new(&ED25519, key)
        .verify(&message, signature)
        .is_ok()
}
