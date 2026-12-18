//! Disposable fixtures only. Two separate authority keys are provisioned before
//! the candidate owner appears. The test supplies the independent comparisons.
use super::{Identity, Uuid, operator};
pub(super) use daemon_core::pairing::Challenge;
use daemon_core::pairing::{
    Action, Confirmation, Fingerprints, Key, Proof, Role, Sessions, Subject,
};
use ring::signature::{Ed25519KeyPair, KeyPair as _};

pub(super) struct Keys {
    pub owner: Ed25519KeyPair,
}

impl Keys {
    pub fn ephemeral() -> Self {
        Self { owner: key() }
    }
}

pub(super) struct Authorities {
    pub hub: Ed25519KeyPair,
    pub admin: Ed25519KeyPair,
    pub session: Uuid,
    pub until: i64,
}

impl Authorities {
    pub fn provision() -> Self {
        Self {
            hub: key(),
            admin: key(),
            session: Uuid::now_v7(),
            until: 3600,
        }
    }

    pub fn sessions(&self, who: &Identity) -> Sessions {
        Sessions {
            operator: operator().id.into(),
            browser: who.token(),
            administrator: self.session,
            hub_key: public(&self.hub),
            administrator_key: public(&self.admin),
        }
    }

    pub fn propose(
        &self,
        state: (Subject, i32),
        who: &Identity,
        keys: &Keys,
        action: Action,
    ) -> Challenge {
        let mut nonce = [0; 32];
        getrandom::fill(&mut nonce).unwrap();
        Challenge {
            operation: Uuid::now_v7(),
            nonce,
            subject: state.0,
            sessions: self.sessions(who),
            action,
            owner: public(&keys.owner),
            issued: i64::from(state.1),
        }
    }

    pub fn sign(&self, p: Challenge, keys: &Keys) -> Signed {
        let pins = Fingerprints::of(public(&self.hub), public(&keys.owner));
        self.confirm(p, keys, (pins, pins))
    }

    pub fn confirm(
        &self,
        p: Challenge,
        keys: &Keys,
        (browser, machine): (Fingerprints, Fingerprints),
    ) -> Signed {
        let proof = Proof {
            hub: Confirmation {
                compared: browser,
                signature: sign(&self.hub, p.message(Role::Hub, browser)),
            },
            machine: Confirmation {
                compared: machine,
                signature: sign(&self.admin, p.message(Role::Administrator, machine)),
            },
            possession: sign(&keys.owner, p.message(Role::Owner, machine)),
        };
        Signed { proposal: p, proof }
    }
}

fn sign(key: &Ed25519KeyPair, message: [u8; 32]) -> [u8; 64] {
    key.sign(&message).as_ref().try_into().unwrap()
}

pub(super) fn public(key: &Ed25519KeyPair) -> Key {
    key.public_key().as_ref().try_into().unwrap()
}

pub(super) fn key() -> Ed25519KeyPair {
    let seed = ring::rand::SystemRandom::new();
    Ed25519KeyPair::from_pkcs8(Ed25519KeyPair::generate_pkcs8(&seed).unwrap().as_ref()).unwrap()
}

#[derive(Clone)]
pub(super) struct Signed {
    pub proposal: Challenge,
    pub proof: Proof,
}

#[derive(sqlx::FromRow)]
pub(super) struct Row {
    hub: Uuid,
    device: Uuid,
    enrollment: Uuid,
    epoch: Uuid,
    generation: i32,
}

impl Row {
    pub fn subject(self, previous: Option<Vec<u8>>) -> Subject {
        Subject {
            hub: self.hub,
            device: self.device,
            enrollment: self.enrollment,
            epoch: self.epoch,
            generation: self.generation,
            previous: previous.map(|v| v.try_into().unwrap()),
        }
    }
}
