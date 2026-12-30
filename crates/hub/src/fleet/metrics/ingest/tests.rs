mod answering;
mod automatic_access;
mod credential;
mod distribution;
mod enrolment;
mod managed_polls;
mod refusals;
mod renewal;
mod stale;
mod thread_upload;
mod throttle;
mod turns;
mod update;

use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use daemon_core::{
    device_key::{FileKey, Header, NONCE_BYTES, Proof, Request as SignedText, Subject},
    wire::{DaemonToken, EnrolmentCode, KeyAlgorithm, KeyKind, KeyOffer},
};
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt as _;
use uuid::Uuid;

use super::{
    enrolment::{enrol, make_code, redeem},
    routes::{Deadlines, daemon_router_within},
};
use crate::{
    clock::{Clock, FixedClock},
    fleet::events::{Bus, ClientAddr},
    ids::DeviceId,
};

/// The answer to a stored batch of a device with no key: `Accepted` with the identity of the hub
/// (R-812), so never `204`.
pub(in crate::fleet::metrics::ingest) const STORED_KEYLESS: StatusCode = StatusCode::OK;

/// pve-01 of the devices fixture.
/// The renewal of `current` to `next` with no key, at `now`; `None` when it renewed nothing.
pub(in crate::fleet::metrics::ingest) async fn renewed(
    pool: &PgPool,
    (current, next): (&DaemonToken, DaemonToken),
    now: DateTime<Utc>,
) -> Option<daemon_core::wire::Renewed> {
    match super::renewal::renew(pool, (current, next), (None, None), now)
        .await
        .unwrap()
    {
        super::renewal::Renewal::Renewed(renewed) => Some(renewed),
        _ => None,
    }
}

pub(in crate::fleet::metrics::ingest) fn pve() -> DeviceId {
    "0190a000-0000-7000-8002-000000000001".parse().unwrap()
}

pub(in crate::fleet::metrics::ingest) async fn database_now(pool: &PgPool) -> DateTime<Utc> {
    let now: DateTime<Utc> = sqlx::query_scalar("SELECT pg_catalog.now()")
        .fetch_one(pool)
        .await
        .unwrap();
    now.duration_trunc(TimeDelta::seconds(1)).unwrap()
}

pub(in crate::fleet::metrics::ingest) async fn push(
    pool: &PgPool,
    now: DateTime<Utc>,
    token: &DaemonToken,
    batch: &Value,
) -> StatusCode {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(now));
    let router = daemon_router_within(pool.clone(), Bus::new(16), clock, Deadlines::HUB);
    let mut request = Request::post("/daemon/v1/push")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", token.expose()))
        .body(Body::from(batch.to_string()))
        .unwrap();
    let client = ClientAddr("100.64.0.7".parse().unwrap());
    request.extensions_mut().insert(client);
    router.oneshot(request).await.unwrap().status()
}

pub(in crate::fleet::metrics::ingest) async fn enrolled_pve(
    pool: &PgPool,
    now: DateTime<Utc>,
    seed: u8,
) -> DaemonToken {
    enrolled(pool, pve(), now, seed).await
}

pub(in crate::fleet::metrics::ingest) async fn enrolled(
    pool: &PgPool,
    device: DeviceId,
    now: DateTime<Utc>,
    seed: u8,
) -> DaemonToken {
    enrolled_with(pool, (device, None), now, seed).await.0
}

/// A daemon enrolled with a key, which the enrolment `confirmed` (K10 Section 15.4): it signs
/// its requests as the daemon does.
pub(in crate::fleet::metrics::ingest) struct Keyed {
    pub token: DaemonToken,
    key: FileKey,
    device: DeviceId,
    hub: Uuid,
}

impl Keyed {
    /// The identifier of the key, which the enrolment `confirmed`.
    pub fn key_id(&self) -> daemon_core::device_key::KeyId {
        self.key.public().id()
    }

    /// The `Anima-Signature` of `POST path` with `body` at `now`.
    pub fn header(&self, path: &str, body: &[u8], now: DateTime<Utc>) -> String {
        let mut bytes = [0; NONCE_BYTES];
        getrandom::fill(&mut bytes).unwrap();
        let nonce = Header::nonce_text(bytes);
        let text = SignedText {
            hub: self.hub,
            method: "POST",
            path,
            device: self.device.into(),
            time: now,
            nonce: &nonce,
            subject: Subject::Body(body),
        }
        .text();
        let signature = self.key.sign(&text).unwrap();
        Header::new(self.key.public().id(), now, bytes, signature).render()
    }
}

pub(in crate::fleet::metrics::ingest) async fn keyed(
    pool: &PgPool,
    device: DeviceId,
    now: DateTime<Utc>,
    seed: u8,
) -> Keyed {
    let key = FileKey::generate().unwrap();
    let (token, hub) = enrolled_with(pool, (device, Some(&key)), now, seed).await;
    Keyed {
        token,
        key,
        device,
        hub,
    }
}

async fn enrolled_with(
    pool: &PgPool,
    (device, key): (DeviceId, Option<&FileKey>),
    now: DateTime<Utc>,
    seed: u8,
) -> (DaemonToken, Uuid) {
    let code = EnrolmentCode::from_random([seed; 16]);
    let presented = EnrolmentCode::parse(code.expose()).unwrap();
    let offer = key.map(|key| KeyOffer {
        algorithm: KeyAlgorithm::Es256,
        public: key.public(),
        kind: KeyKind::File,
        proof: key
            .sign(
                &Proof::Enrol {
                    code: code.expose(),
                }
                .text(),
            )
            .unwrap(),
    });
    let mut conn = pool.acquire().await.unwrap();
    make_code(&mut conn, device, code, now).await.unwrap();
    drop(conn);
    let redeemed = redeem(pool, &presented, now).await.unwrap().unwrap();
    let token = DaemonToken::from_random([seed; 32]);
    let kept = DaemonToken::parse(token.expose()).unwrap();
    let address = "100.64.0.7".parse().unwrap();
    let key = offer.as_ref().map(|offer| (offer, address));
    let enrolled = enrol(pool, &Bus::new(4), (redeemed, token, key), now)
        .await
        .unwrap()
        .unwrap();
    (kept, enrolled.hub.unwrap())
}

async fn token_hashes(pool: &PgPool) -> (Vec<u8>, Option<Vec<u8>>) {
    sqlx::query_as(
        "SELECT token_sha256, next_token_sha256 FROM metrics.daemons WHERE device_id = $1",
    )
    .bind(pve())
    .fetch_one(pool)
    .await
    .unwrap()
}
