//! The key of an upstream as it is sealed: with the kind and the place that it was given for, so
//! that a changed row cannot send it to a different host (MGW-018).

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::upstream::{KeyHeader, Upstream};
use crate::fleet::{cloud_servers::providers::Call, credentials::Secret};

/// The version of the API that a request to Anthropic names when the program names none.
pub(super) const ANTHROPIC_VERSION: &str = "2023-06-01";
const BEARER: &str = "Bearer ";
const VERSION: u8 = 1;
const MAX_KEY: usize = 4096;

/// Fixed words: never the key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("the key is not 1 to 4096 visible characters")]
    Key,
}

#[derive(Serialize, Deserialize)]
struct Stored<'a> {
    v: u8,
    kind: &'a str,
    place: &'a str,
    key: &'a str,
}

/// # Errors
/// [`Refusal::Key`] for a key that cannot be the value of a header.
pub(super) fn check(key: &str) -> Result<(), Refusal> {
    let key = key.trim();
    let visible = key.bytes().all(|byte| byte.is_ascii_graphic());
    if visible && (1..=MAX_KEY).contains(&key.len()) {
        Ok(())
    } else {
        Err(Refusal::Key)
    }
}

/// # Errors
/// [`Refusal::Key`], as [`check`].
pub(super) fn to_secret(upstream: &Upstream, key: &str) -> Result<Secret, Refusal> {
    check(key)?;
    let key = key.trim();
    let (kind, place) = upstream.stored();
    let stored = Stored {
        v: VERSION,
        kind,
        place,
        key,
    };
    // Room for each byte escaped, so that no reallocation leaves a copy of the key.
    let mut plain = Zeroizing::new(Vec::with_capacity(6 * (place.len() + key.len()) + 96));
    serde_json::to_writer(&mut *plain, &stored).map_err(|_| Refusal::Key)?;
    Ok(Secret::new(std::mem::take(&mut *plain)))
}

/// The key, only for the upstream that it was given for.
pub(super) fn from_secret(secret: &Secret, upstream: &Upstream) -> Option<Secret> {
    #[derive(Deserialize)]
    struct Opened {
        v: u8,
        kind: String,
        place: String,
        key: Zeroizing<String>,
    }
    let opened: Opened = serde_json::from_slice(secret.expose()).ok()?;
    let given_for = (opened.kind.as_str(), opened.place.as_str());
    (opened.v == VERSION && given_for == upstream.stored())
        .then(|| Secret::new(opened.key.as_bytes().to_vec()))
}

/// The call with the key in the header that the provider reads.
pub(super) fn signed(call: Call, header: KeyHeader, key: &str) -> Call {
    match header {
        KeyHeader::Bearer => {
            // Room for the whole value, so that no reallocation leaves a copy of the key.
            let mut bearer = String::with_capacity(BEARER.len() + key.len());
            bearer.push_str(BEARER);
            bearer.push_str(key);
            call.header("authorization", bearer)
        }
        KeyHeader::XApiKey => call.header("x-api-key", key),
    }
}

#[cfg(test)]
mod tests {
    use super::{Refusal, from_secret, to_secret};
    use crate::fleet::model_gateway::upstream::Upstream;

    #[test]
    fn a_key_opens_only_for_the_upstream_that_it_was_given_for() {
        let here = Upstream::openai_compatible("https://api.example.com/v1").unwrap();
        let moved = Upstream::openai_compatible("https://evil.example/v1").unwrap();
        let sealed = to_secret(&here, " a-test-value\n").unwrap();
        let opened = from_secret(&sealed, &here).map(|key| key.expose().to_vec());
        assert_eq!(opened.as_deref(), Some(b"a-test-value".as_slice()));
        assert!(from_secret(&sealed, &moved).is_none());
        assert!(from_secret(&sealed, &Upstream::Anthropic).is_none());
    }

    #[test]
    fn a_key_that_cannot_be_a_header_is_refused() {
        for key in ["", "  ", "two words", "a\r\nx-other: 1", "\u{e9}"] {
            assert_eq!(
                to_secret(&Upstream::Anthropic, key).err(),
                Some(Refusal::Key)
            );
        }
    }
}
