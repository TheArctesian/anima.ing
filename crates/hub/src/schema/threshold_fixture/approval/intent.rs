//! The one-use browser review binds the exact proposal, authority, and trusted boot.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, TimeDelta, Utc};
use serde::Serialize;
use subtle::ConstantTimeEq as _;
use uuid::Uuid;

use super::time::Stamp;
use crate::{
    fleet::credentials::Vault,
    ids::{OperatorId, TokenId},
};

const REVIEW_TTL: TimeDelta = TimeDelta::minutes(2);
const ENCODED_LENGTH: usize = 75;
const CLOCK_BYTES: usize = 24;
const WIRE_BYTES: usize = CLOCK_BYTES + 32;

#[derive(Serialize)]
pub(super) struct ReviewBinding<'a> {
    pub(super) origin: &'a str,
    pub(super) operator: OperatorId,
    pub(super) browser_session: TokenId,
    pub(super) request: Uuid,
    pub(super) revision: Uuid,
    pub(super) proposal_digest: &'a [u8; 32],
    pub(super) source_generation: Uuid,
    pub(super) boot: &'a [u8; 32],
}

pub(super) struct Window {
    pub(super) starts_at: DateTime<Utc>,
    pub(super) ends_at: DateTime<Utc>,
    pub(super) deadline_millis: u64,
}

pub(super) fn issue(
    vault: &Vault,
    binding: &ReviewBinding<'_>,
    (now, deadline): (Stamp, DateTime<Utc>),
) -> Result<Option<String>, serde_json::Error> {
    let expires = deadline.min(now.wall + REVIEW_TTL);
    let Ok(milliseconds) = u64::try_from((expires - now.wall).num_milliseconds()) else {
        return Ok(None);
    };
    if milliseconds == 0 {
        return Ok(None);
    }
    let Some(monotonic) = now.elapsed_millis.checked_add(milliseconds) else {
        return Ok(None);
    };
    let mut intent = [0_u8; WIRE_BYTES];
    intent[..8].copy_from_slice(&now.wall.timestamp_micros().to_be_bytes());
    intent[8..16].copy_from_slice(&expires.timestamp_micros().to_be_bytes());
    intent[16..CLOCK_BYTES].copy_from_slice(&monotonic.to_be_bytes());
    let tag = authenticator(vault, binding, &intent[..CLOCK_BYTES])?;
    intent[CLOCK_BYTES..].copy_from_slice(tag.as_ref());
    Ok(Some(URL_SAFE_NO_PAD.encode(intent)))
}

pub(super) fn verify(
    vault: &Vault,
    binding: &ReviewBinding<'_>,
    value: &str,
) -> Result<Option<Window>, serde_json::Error> {
    let Some(decoded) = decode(value) else {
        return Ok(None);
    };
    let expected = authenticator(vault, binding, &decoded[..CLOCK_BYTES])?;
    if !bool::from(expected.as_ref().ct_eq(&decoded[CLOCK_BYTES..])) {
        return Ok(None);
    }
    let (starts_at, ends_at) = (
        i64::from_be_bytes(decoded[..8].try_into().expect("eight issuance bytes")),
        i64::from_be_bytes(decoded[8..16].try_into().expect("eight expiry bytes")),
    );
    let deadline_millis = u64::from_be_bytes(
        decoded[16..CLOCK_BYTES]
            .try_into()
            .expect("eight monotonic bytes"),
    );
    Ok(DateTime::from_timestamp_micros(starts_at)
        .zip(DateTime::from_timestamp_micros(ends_at))
        .filter(|(starts_at, ends_at)| starts_at < ends_at)
        .map(|(starts_at, ends_at)| Window {
            starts_at,
            ends_at,
            deadline_millis,
        }))
}

pub(super) fn is_canonical_wire(value: &str) -> bool {
    decode(value).is_some()
}

fn decode(value: &str) -> Option<[u8; WIRE_BYTES]> {
    if value.len() != ENCODED_LENGTH {
        return None;
    }
    URL_SAFE_NO_PAD
        .decode(value)
        .ok()
        .filter(|decoded| URL_SAFE_NO_PAD.encode(decoded) == value)
        .and_then(|decoded| decoded.try_into().ok())
}

fn authenticator(
    vault: &Vault,
    binding: &ReviewBinding<'_>,
    clock_bytes: &[u8],
) -> Result<ring::hmac::Tag, serde_json::Error> {
    let review = serde_json::to_vec(&(
        "anima/hosting/device-threshold/review/v1",
        binding,
        clock_bytes,
    ))?;
    Ok(vault.threshold_review_authenticator(&review))
}
