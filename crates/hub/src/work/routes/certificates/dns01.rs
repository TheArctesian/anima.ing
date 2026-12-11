//! The challenge `DNS-01` (RFC 8555 Section 8.4; R-NEW-odhost44, Section 12.5): the name and the
//! value of the `TXT` record that the authority reads, where the hub writes it ([`Placement`]),
//! and the interface of the DNS zone that the hub writes it in. The values are pure; the writes
//! are I/O behind [`DnsZone`].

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
    /// The records `TXT` named `name` that hold `value`: the ones that a write whose answer did
    /// not arrive may have made.
    async fn find_txt(&self, name: &str, value: &str) -> Result<Vec<RecordId>, ZoneError>;
}

/// Where the hub writes the record of the challenge of a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// At `_acme-challenge.<name>`, in the zone of the names: only names in that zone.
    InZone,
    /// At the target of the `CNAME` `_acme-challenge.<name>`, which must be below the zone of the
    /// hub, a zone that holds nothing else (R-NEW-h22poolzone). Any proven name can use it.
    Delegated,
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

/// The longest name of DNS, in characters, with no dot at the end.
const NAME_MAX: usize = 253;

/// The target of a `CNAME` of a challenge, when it is a plain name strictly below `zone`: lower
/// case, with no dot at the end. `None` for a target outside the zone, at its top or not a name.
#[must_use]
pub fn delegated_target(target: &str, zone: &str) -> Option<String> {
    let target = target
        .strip_suffix('.')
        .unwrap_or(target)
        .to_ascii_lowercase();
    let zone = zone.trim_end_matches('.').to_ascii_lowercase();
    let labels_valid = target.split('.').all(|label| {
        (1..=63).contains(&label.len())
            && label
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    });
    let below = !zone.is_empty() && target.ends_with(&format!(".{zone}"));
    (target.len() <= NAME_MAX && labels_valid && below).then_some(target)
}

/// Whether `name` is `domain` or below it.
#[must_use]
pub fn in_zone(name: &RouteName, domain: &str) -> bool {
    let name = name.as_str().to_ascii_lowercase();
    let domain = domain.trim_end_matches('.').to_ascii_lowercase();
    !domain.is_empty() && (name == domain || name.ends_with(&format!(".{domain}")))
}
