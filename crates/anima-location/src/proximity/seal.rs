//! A DNS label holds 63 octets. Split one AEAD message across two PTR
//! instances, each carrying the same nonce so browsers can return any order.
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use daemon_core::wire::NetworkObservation;
use ring::{
    aead, hmac,
    rand::{SecureRandom as _, SystemRandom},
};
use std::collections::HashMap;

const DOMAIN: &[u8] = b"anima/_anima-map._udp.local./v1";
type Nonce = [u8; 12];
type Half = [u8; 26]; // (4 timestamp bytes + 32 token bytes + 16 tag bytes) / 2

fn key(scope: [u8; 32]) -> Option<aead::LessSafeKey> {
    if scope == [0; 32] {
        return None;
    }
    let secret = hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, &scope), DOMAIN);
    let key = aead::UnboundKey::new(&aead::CHACHA20_POLY1305, secret.as_ref()).ok()?;
    Some(aead::LessSafeKey::new(key))
}

pub(super) fn names(scope: [u8; 32], sample: NetworkObservation) -> Option<[String; 2]> {
    let mut nonce = [0; 12];
    SystemRandom::new().fill(&mut nonce).ok()?;
    let mut body = u32::try_from(sample.at.timestamp())
        .ok()?
        .to_be_bytes()
        .to_vec();
    body.extend(sample.token?);
    key(scope)?
        .seal_in_place_append_tag(
            aead::Nonce::assume_unique_for_key(nonce),
            aead::Aad::from(DOMAIN),
            &mut body,
        )
        .ok()?;
    let label = |prefix: char, bytes: &[u8]| {
        let payload = URL_SAFE_NO_PAD.encode([nonce.as_slice(), bytes].concat());
        format!("{prefix}{payload}")
    };
    let (left, right) = body.split_at(26);
    Some([label('a', left), label('b', right)])
}

fn fragment(name: &str) -> Option<(Nonce, usize, Half)> {
    if name.len() != 52 {
        return None;
    }
    let (prefix, payload) = name.as_bytes().split_first()?;
    let slot = match prefix {
        b'a' => 0,
        b'b' => 1,
        _ => return None,
    };
    let bytes = URL_SAFE_NO_PAD.decode(payload).ok()?;
    let (nonce, half) = bytes.split_at_checked(12)?;
    Some((nonce.try_into().ok()?, slot, half.try_into().ok()?))
}

fn open(
    key: &aead::LessSafeKey,
    nonce: Nonce,
    halves: [Option<Half>; 2],
    now: DateTime<Utc>,
) -> Option<NetworkObservation> {
    let [left, right] = halves;
    let mut body = [left?, right?].concat();
    let plain = key
        .open_in_place(
            aead::Nonce::assume_unique_for_key(nonce),
            aead::Aad::from(DOMAIN),
            &mut body,
        )
        .ok()?;
    let (seconds, token) = plain.split_at_checked(4)?;
    let at =
        DateTime::from_timestamp_secs(i64::from(u32::from_be_bytes(seconds.try_into().ok()?)))?;
    let token = token.try_into().ok()?;
    let sample = NetworkObservation {
        at,
        token: Some(token),
    };
    sample.valid(now).then_some(sample)
}

/// Accept one distinct authenticated, fresh network across the browse snapshot.
/// A replay during the observation lifetime is possible. Treat this as evidence only.
#[must_use]
pub fn decode(scope: [u8; 32], names: &[String], now: DateTime<Utc>) -> Option<NetworkObservation> {
    if names.len() > 32 {
        return None;
    }
    let key = key(scope)?;
    let mut pairs = HashMap::new();
    for (nonce, slot, half) in names.iter().filter_map(|name| fragment(name)) {
        let part = &mut pairs.entry(nonce).or_insert([None; 2])[slot];
        if part.replace(half).is_some_and(|old| old != half) {
            return None;
        }
    }
    let mut tokens = pairs
        .into_iter()
        .filter_map(|(nonce, pair)| open(&key, nonce, pair, now));
    let first = tokens.next()?;
    tokens.try_fold(first, |latest, other| {
        if latest.token != other.token {
            return None;
        }
        Some(if other.at > latest.at { other } else { latest })
    })
}
