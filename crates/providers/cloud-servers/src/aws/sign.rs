//! AWS Signature Version 4 for a POST to `/` with its parameters in the body.

use std::fmt::Write as _;

use chrono::{DateTime, Utc};
use hmac::{Hmac, KeyInit as _, Mac as _};
use sha2::{Digest as _, Sha256};
use zeroize::Zeroizing;

const ALGORITHM: &str = "AWS4-HMAC-SHA256";

pub struct Key<'a> {
    pub id: &'a str,
    pub secret: &'a str,
}

/// Where and when a signature is good.
pub struct Scope<'a> {
    pub region: &'a str,
    pub service: &'a str,
    pub at: DateTime<Utc>,
}

impl Scope<'_> {
    /// The value of `x-amz-date`.
    pub fn stamp(&self) -> String {
        self.at.format("%Y%m%dT%H%M%SZ").to_string()
    }

    fn day(&self) -> String {
        self.at.format("%Y%m%d").to_string()
    }

    fn text(&self) -> String {
        format!(
            "{}/{}/{}/aws4_request",
            self.day(),
            self.region,
            self.service
        )
    }
}

/// The value of `authorization`. `headers` are the signed ones: small letters, in alphabetical
/// order, with `host` and `x-amz-date`.
pub fn authorization(
    key: &Key<'_>,
    scope: &Scope<'_>,
    headers: &[(&str, &str)],
    body: &[u8],
) -> String {
    let names = (headers.iter().map(|(name, _)| *name))
        .collect::<Vec<_>>()
        .join(";");
    let lines: String = (headers.iter())
        .flat_map(|(name, value)| [*name, ":", value.trim(), "\n"])
        .collect();
    let request = format!("POST\n/\n\n{lines}\n{names}\n{}", sha256(body));
    let place = scope.text();
    let to_sign = format!(
        "{ALGORITHM}\n{}\n{place}\n{}",
        scope.stamp(),
        sha256(request.as_bytes())
    );
    let secret = Zeroizing::new(format!("AWS4{}", key.secret));
    let mut step = Zeroizing::new(secret.as_bytes().to_vec());
    for part in [&scope.day(), scope.region, scope.service, "aws4_request"] {
        step = Zeroizing::new(mac(&step, part).finalize().into_bytes().to_vec());
    }
    let signature = hex(&mac(&step, &to_sign).finalize().into_bytes());
    format!(
        "{ALGORITHM} Credential={}/{place}, SignedHeaders={names}, Signature={signature}",
        key.id
    )
}

/// In small hexadecimal digits.
pub fn sha256(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

fn mac(key: &[u8], text: &str) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
    mac.update(text.as_bytes());
    mac
}
