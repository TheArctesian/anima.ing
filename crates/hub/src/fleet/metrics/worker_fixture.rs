//! Shared signing fixture for Hub and CLI integration tests (K10 Section 15).
use std::sync::Arc;

use chrono::{DateTime, SubsecRound as _, Utc};
use daemon_core::{
    device_key::{FileKey, Header, NONCE_BYTES, Request as Signed},
    wire::{KeyAlgorithm, KeyKind, KeyOffer},
};
pub use daemon_core::{
    device_key::{HEADER, Proof, Subject},
    wire::{COMPOSE_FILE, ENVIRONMENT_FILE},
};
use uuid::Uuid;

/// The key of one enrolled daemon, with what its signatures name.
#[derive(Clone)]
pub struct Signer {
    pub key: Arc<FileKey>,
    pub device: Uuid,
    pub hub: Uuid,
}

impl Signer {
    /// The `Anima-Signature` of a `POST` to `path` covering `subject` at `time`.
    ///
    /// # Panics
    /// Panics if the test key cannot sign a fresh nonce.
    #[must_use]
    pub fn header(&self, path: &str, subject: Subject<'_>, time: DateTime<Utc>) -> String {
        self.header_for(("POST", path), subject, time)
    }

    /// As [`Self::header`], for a request of `method`.
    ///
    /// # Panics
    /// Panics if the test key cannot sign a fresh nonce.
    #[must_use]
    pub fn header_for(
        &self,
        (method, path): (&str, &str),
        subject: Subject<'_>,
        time: DateTime<Utc>,
    ) -> String {
        let time = time.trunc_subsecs(0);
        let mut nonce = [0; NONCE_BYTES];
        getrandom::fill(&mut nonce).unwrap();
        let nonce_text = Header::nonce_text(nonce);
        let text = Signed {
            hub: self.hub,
            method,
            path,
            device: self.device,
            time,
            nonce: &nonce_text,
            subject,
        }
        .text();
        let signature = self.key.sign(&text).unwrap();
        Header::new(self.key.public().id(), time, nonce, signature).render()
    }
}

/// A new key and its offer, with the proof of `proof`.
///
/// # Panics
/// Panics if key generation or signing fails.
#[must_use]
pub fn offer(proof: &Proof<'_>) -> (Arc<FileKey>, KeyOffer) {
    let key = FileKey::generate().unwrap();
    let offer = offer_of(&key, proof);
    (Arc::new(key), offer)
}

/// The offer of `key`, with the proof of `proof`.
///
/// # Panics
/// Panics if signing fails.
#[must_use]
pub fn offer_of(key: &FileKey, proof: &Proof<'_>) -> KeyOffer {
    KeyOffer {
        algorithm: KeyAlgorithm::Es256,
        public: key.public(),
        kind: KeyKind::File,
        proof: key.sign(&proof.text()).unwrap(),
    }
}
