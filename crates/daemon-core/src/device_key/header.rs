//! The header `Anima-Signature` of a signed request (K10 Section 15.5):
//! `v1; key=<key identifier>; time=<RFC 3339 UTC, seconds>; nonce=<base64url of 16 bytes>;
//! sig=<base64url of r and s>`. The members come in this order and in no other.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, SecondsFormat, Utc};

use super::{KeyId, Signature};
use crate::wire::times;

/// The name of the header.
pub const HEADER: &str = "anima-signature";

/// The random bytes of a nonce.
pub const NONCE_BYTES: usize = 16;

/// The members of one `Anima-Signature` header.
#[derive(Clone)]
pub struct Header {
    pub key: KeyId,
    pub time: DateTime<Utc>,
    /// The 22 base64url characters of the nonce.
    pub nonce: String,
    pub signature: Signature,
}

impl Header {
    /// A header for `nonce` (fresh random bytes for each request, also for a request sent again).
    #[must_use]
    pub fn new(
        key: KeyId,
        time: DateTime<Utc>,
        nonce: [u8; NONCE_BYTES],
        signature: Signature,
    ) -> Self {
        Self {
            key,
            time,
            nonce: URL_SAFE_NO_PAD.encode(nonce),
            signature,
        }
    }

    /// The nonce text for `bytes`, as the header and the signed text spell it.
    #[must_use]
    pub fn nonce_text(bytes: [u8; NONCE_BYTES]) -> String {
        URL_SAFE_NO_PAD.encode(bytes)
    }

    #[must_use]
    pub fn render(&self) -> String {
        format!(
            "v1; key={}; time={}; nonce={}; sig={}",
            self.key,
            self.time.to_rfc3339_opts(SecondsFormat::Secs, true),
            self.nonce,
            self.signature.encode()
        )
    }

    /// The header of exactly the form that [`Header::render`] writes, else `None`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split("; ");
        if parts.next()? != "v1" {
            return None;
        }
        let mut member = |name: &str| parts.next()?.strip_prefix(name)?.strip_prefix('=');
        let key = KeyId::parse(member("key")?)?;
        let time = times::parse(member("time")?)?;
        let nonce = member("nonce")?;
        let signature = Signature::decode(member("sig")?)?;
        if parts.next().is_some() || !is_nonce(nonce) {
            return None;
        }
        Some(Self {
            key,
            time,
            nonce: nonce.to_owned(),
            signature,
        })
    }
}

fn is_nonce(text: &str) -> bool {
    URL_SAFE_NO_PAD
        .decode(text)
        .is_ok_and(|bytes| bytes.len() == NONCE_BYTES)
}
