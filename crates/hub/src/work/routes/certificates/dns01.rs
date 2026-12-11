//! The challenge `DNS-01` (RFC 8555 Section 8.4; R-NEW-odhost44, Section 12.5): the name and the
//! value of the `TXT` record that the authority reads, and the interface of the DNS zone that the
//! hub writes it in. The values are pure; the writes are I/O behind [`DnsZone`].

use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest as _, Sha256};

use crate::work::routes::names::RouteName;

/// The identifier that the zone gave to a record the hub wrote. It is checked before it is kept:
/// it goes into the path of a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordId(String);

impl RecordId {
    /// Lower-case hex of 1 to 64 digits, the form of the identifiers of Cloudflare.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let valid = (1..=64).contains(&text.len())
            && text
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
        valid.then(|| Self(text.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Why the zone did not write or remove a record. Holds no token and no answer of the API
/// (LOG-007).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ZoneError {
    #[error("the DNS provider refused the token")]
    Unauthorised,
    #[error("the DNS provider refused the record")]
    Refused,
    #[error("the DNS provider did not answer")]
    Unavailable,
    #[error("the answer of the DNS provider cannot be read")]
    Unreadable,
}

/// The one DNS zone in which this hub may write the records of its challenges.
#[async_trait]
pub trait DnsZone: Send + Sync {
    /// The domain of the zone, in lower case, with no dot at the end.
    fn domain(&self) -> &str;
    /// Writes a `TXT` record `name` with `value` and returns its identifier.
    async fn put_txt(&self, name: &str, value: &str) -> Result<RecordId, ZoneError>;
    /// Removes the record. A record that is already gone is no error.
    async fn remove(&self, record: &RecordId) -> Result<(), ZoneError>;
}

/// The name of the record of the challenge of `name`.
#[must_use]
pub fn challenge_name(name: &RouteName) -> String {
    format!("_acme-challenge.{name}")
}

/// The value of the record: base64url, with no padding, of the SHA-256 digest of the key
/// authorization.
#[must_use]
pub fn txt_value(key_authorization: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(key_authorization.as_bytes()))
}

/// Whether `name` is `domain` or below it.
#[must_use]
pub fn in_zone(name: &RouteName, domain: &str) -> bool {
    let name = name.as_str().to_ascii_lowercase();
    let domain = domain.trim_end_matches('.').to_ascii_lowercase();
    !domain.is_empty() && (name == domain || name.ends_with(&format!(".{domain}")))
}
