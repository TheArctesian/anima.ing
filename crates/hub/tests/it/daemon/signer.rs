//! The device key of each daemon a test enrols (K10 Section 15; R-NEW-w7key): the harness
//! signs each request whose bearer token it gave out, as the daemon does.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use axum::{
    body::Body,
    http::{HeaderValue, Request, header},
};
use chrono::{DateTime, SubsecRound as _, Utc};
use daemon_core::{
    artifact,
    device_key::{FileKey, HEADER, Header, NONCE_BYTES, Proof, Request as Signed, Subject},
    wire::{KeyAlgorithm, KeyKind, KeyOffer},
};
use http_body_util::BodyExt as _;
use uuid::Uuid;

/// A request the harness leaves unsigned: a test of a thief with the token alone.
#[derive(Clone, Copy)]
pub struct Unsigned;

/// The key of one enrolled daemon, with what its signatures name.
#[derive(Clone)]
pub struct Signer {
    pub key: Arc<FileKey>,
    pub device: Uuid,
    pub hub: Uuid,
}

impl Signer {
    /// The `Anima-Signature` of a request to `path` covering `subject` at `time`.
    pub fn header(&self, path: &str, subject: Subject<'_>, time: DateTime<Utc>) -> String {
        let time = time.trunc_subsecs(0);
        let mut nonce = [0; NONCE_BYTES];
        getrandom::fill(&mut nonce).unwrap();
        let nonce_text = Header::nonce_text(nonce);
        let text = Signed {
            hub: self.hub,
            method: "POST",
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
pub fn offer(proof: &Proof<'_>) -> (Arc<FileKey>, KeyOffer) {
    let key = FileKey::generate().unwrap();
    let offer = offer_of(&key, proof);
    (Arc::new(key), offer)
}

/// The offer of `key`, with the proof of `proof`.
pub fn offer_of(key: &FileKey, proof: &Proof<'_>) -> KeyOffer {
    KeyOffer {
        algorithm: KeyAlgorithm::Es256,
        public: key.public(),
        kind: KeyKind::File,
        proof: key.sign(&proof.text()).unwrap(),
    }
}

/// The signer of each bearer token the harness gave out.
#[derive(Clone, Default)]
pub struct Signers(Arc<Mutex<HashMap<String, Signer>>>);

impl Signers {
    pub fn keep(&self, token: &str, signer: Signer) {
        self.0.lock().unwrap().insert(token.to_owned(), signer);
    }

    pub fn of(&self, token: &str) -> Option<Signer> {
        self.0.lock().unwrap().get(token).cloned()
    }

    /// `request` with the signature of the key of its bearer token, unless it is [`Unsigned`],
    /// already signed, or its token is not one the harness gave out.
    pub async fn sign(&self, request: Request<Body>, now: DateTime<Utc>) -> Request<Body> {
        let signer = request
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .and_then(|token| self.of(token));
        let Some(signer) = signer else {
            return request;
        };
        if request.extensions().get::<Unsigned>().is_some()
            || request.headers().contains_key(HEADER)
        {
            return request;
        }
        let path = request.uri().path().to_owned();
        if path == artifact::ROUTE {
            let value = |name: &str| {
                request
                    .headers()
                    .get(name)
                    .and_then(|value| value.to_str().ok())
                    .unwrap_or_default()
                    .to_owned()
            };
            let values = [
                value(artifact::JOB),
                value(artifact::ATTEMPT),
                value(artifact::BYTES),
                value(artifact::ARCHIVE),
                value(artifact::MANIFEST),
            ];
            let subject = Subject::Artifact(values.each_ref().map(String::as_str));
            let signature = signer.header(&path, subject, now);
            let mut request = request;
            request
                .headers_mut()
                .insert(HEADER, HeaderValue::from_str(&signature).unwrap());
            return request;
        }
        let (mut parts, body) = request.into_parts();
        let bytes = body.collect().await.unwrap().to_bytes();
        let signature = signer.header(&path, Subject::Body(&bytes), now);
        parts
            .headers
            .insert(HEADER, HeaderValue::from_str(&signature).unwrap());
        Request::from_parts(parts, Body::from(bytes))
    }
}
