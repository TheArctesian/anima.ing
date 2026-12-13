//! The device key of each daemon a test enrols (K10 Section 15; R-750): the harness
//! signs each request whose bearer token it gave out, as the daemon does.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use anima_hub::clock::Clock;
pub use anima_hub::fleet::metrics::worker_fixture::{Signer, offer, offer_of};
use axum::{
    Router,
    body::Body,
    http::{HeaderValue, Request, header},
};
use chrono::{DateTime, Utc};
use daemon_core::{
    artifact,
    device_key::{FileKey, HEADER, Subject},
};
use http_body_util::BodyExt as _;
/// The receipt header of the upload of a checkpoint (`contracts/managed-code.md`).
const CHECKPOINT_RECEIPT: &str = "anima-workspace-checkpoint";

/// A request the harness leaves unsigned: a test of a thief with the token alone.
#[derive(Clone, Copy)]
pub struct Unsigned;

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

    /// Keeps `key` for the token of the `Enrolled` answer `text`.
    pub fn keep_enrolled(&self, text: &str, key: Arc<FileKey>) {
        let enrolled: serde_json::Value = serde_json::from_str(text).unwrap();
        let id = |name: &str| enrolled[name].as_str().unwrap().parse().unwrap();
        let signer = Signer {
            key,
            device: id("device"),
            hub: id("hub"),
        };
        self.keep(enrolled["token"].as_str().unwrap(), signer);
    }

    /// Keeps the signer of `token` for the next token of the renewal answer `text`, if any.
    pub fn keep_renewed(&self, token: &str, text: &str) {
        let next = serde_json::from_str::<serde_json::Value>(text)
            .ok()
            .and_then(|renewed| renewed["token"].as_str().map(str::to_owned));
        if let (Some(next), Some(signer)) = (next, self.of(token)) {
            self.keep(&next, signer);
        }
    }

    /// `app` with each request signed by [`Self::sign`] at the time of `clock`, as the daemon
    /// signs it.
    pub fn signing(&self, app: Router, clock: Arc<dyn Clock>) -> Router {
        let signers = self.clone();
        app.layer(axum::middleware::from_fn(
            move |request: Request<Body>, next: axum::middleware::Next| {
                let (signers, clock) = (signers.clone(), clock.clone());
                async move { next.run(signers.sign(request, clock.now()).await).await }
            },
        ))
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
        let method = request.method().as_str().to_owned();
        if let Some(receipt) = request.headers().get(CHECKPOINT_RECEIPT) {
            // The upload of a checkpoint signs its receipt header in place of the streamed body
            // (R-811).
            let subject = Subject::Body(receipt.as_bytes());
            let signature = signer.header_for((&method, &path), subject, now);
            let mut request = request;
            request
                .headers_mut()
                .insert(HEADER, HeaderValue::from_str(&signature).unwrap());
            return request;
        }
        let (mut parts, body) = request.into_parts();
        let bytes = body.collect().await.unwrap().to_bytes();
        let signature = signer.header_for((&method, &path), Subject::Body(&bytes), now);
        parts
            .headers
            .insert(HEADER, HeaderValue::from_str(&signature).unwrap());
        Request::from_parts(parts, Body::from(bytes))
    }
}
