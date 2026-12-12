//! The one-use browser review binds the exact proposal, authority and expiry.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, TimeDelta, Utc};
use serde::Serialize;
use subtle::ConstantTimeEq as _;
use uuid::Uuid;

use crate::{
    fleet::credentials::Vault,
    ids::{OperatorId, TokenId},
};

const REVIEW_TTL: TimeDelta = TimeDelta::minutes(2);
const ENCODED_LENGTH: usize = 54;

#[derive(Serialize)]
pub(super) struct ReviewBinding<'a> {
    pub(super) origin: &'a str,
    pub(super) operator: OperatorId,
    pub(super) browser_session: TokenId,
    pub(super) request: Uuid,
    pub(super) revision: Uuid,
    pub(super) proposal_digest: &'a [u8; 32],
    pub(super) source_generation: Uuid,
}

pub(super) fn issue(
    vault: &Vault,
    binding: &ReviewBinding<'_>,
    (now, deadline): (DateTime<Utc>, DateTime<Utc>),
) -> Result<Option<String>, serde_json::Error> {
    // Round toward earlier expiry to make the canonical wire representation whole seconds.
    let expires = deadline.min(now + REVIEW_TTL).timestamp();
    if expires <= now.timestamp() {
        return Ok(None);
    }
    let mut intent = [0_u8; 40];
    intent[..8].copy_from_slice(&expires.to_be_bytes());
    intent[8..].copy_from_slice(authenticator(vault, binding, expires)?.as_ref());
    Ok(Some(URL_SAFE_NO_PAD.encode(intent)))
}

pub(super) fn verify(
    vault: &Vault,
    binding: &ReviewBinding<'_>,
    value: &str,
) -> Result<Option<DateTime<Utc>>, serde_json::Error> {
    if !is_canonical_wire(value) {
        return Ok(None);
    }
    let Some(decoded) = URL_SAFE_NO_PAD
        .decode(value)
        .ok()
        .and_then(|bytes| <[u8; 40]>::try_from(bytes).ok())
    else {
        return Ok(None);
    };
    let (expires, received) = decoded.split_at(8);
    let expiry = i64::from_be_bytes(expires.try_into().expect("the expiry is eight bytes"));
    let expected = authenticator(vault, binding, expiry)?;
    if !bool::from(expected.as_ref().ct_eq(received)) {
        return Ok(None);
    }
    Ok(DateTime::<Utc>::from_timestamp(expiry, 0))
}

pub(super) fn is_canonical_wire(value: &str) -> bool {
    if value.len() != ENCODED_LENGTH {
        return false;
    }
    URL_SAFE_NO_PAD
        .decode(value)
        .is_ok_and(|decoded| decoded.len() == 40 && URL_SAFE_NO_PAD.encode(decoded) == value)
}

fn authenticator(
    vault: &Vault,
    binding: &ReviewBinding<'_>,
    expiry: i64,
) -> Result<ring::hmac::Tag, serde_json::Error> {
    let review =
        serde_json::to_vec(&("anima/hosting/device-threshold/review/v1", binding, expiry))?;
    Ok(vault.threshold_review_authenticator(&review))
}
