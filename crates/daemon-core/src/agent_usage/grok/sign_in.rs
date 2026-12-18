//! The grok.com sign-in of Grok in `<grok>/auth.json` (AU-21, R-NEW-groklimits): the one token
//! that Anima.ing reads, for the one billing address of Grok, and the identity of its account.
//!
//! The layout is the one that Grok 1.0.106 documents for its own token: the entry
//! `"https://accounts.x.ai/sign-in"` of the file, whose `key` is the bearer token. Of that entry
//! only `key`, `user_id`, `email` and `expires_at` are read; each other entry and field (a refresh
//! token, an API key, the token of another sign-in) is skipped and never kept. An error names
//! what is missing and never repeats a byte of the file.

use std::fmt;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use zeroize::Zeroizing;

use crate::agent_usage::account::Address;

/// The name of the file of the sign-in in the configuration folder of Grok.
pub const SIGN_IN_FILE: &str = "auth.json";

/// The most bytes of the file that are read: a few sign-ins of a few KiB each.
pub const MAX_SIGN_IN_BYTES: u64 = 64 * 1024;

/// The most bytes of a token that goes into a header.
const MAX_TOKEN: usize = 8 * 1024;

/// The most bytes of the identifier of an account.
const MAX_IDENTIFIER: usize = 256;

/// A `expires_at` number at or below this is in seconds; above it, in milliseconds.
const LARGEST_SECONDS: f64 = 1e12;

/// Why a sign-in gives no token. No variant holds text of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SignInError {
    #[error("the Grok sign-in file is not JSON of the known form")]
    Unreadable,
    #[error("the Grok sign-in file holds no grok.com sign-in")]
    NoSignIn,
    #[error("the grok.com sign-in holds no usable token")]
    NoToken,
    #[error("the grok.com sign-in names no account")]
    NoAccount,
    #[error("the grok.com sign-in has expired")]
    Expired,
}

/// The bearer token of the grok.com sign-in. It is wiped from memory when dropped; its `Debug`
/// shows no text, and it has no `Display` and no `Serialize`, so no log line, error, batch or
/// file can hold it (R-NEW-groklimits, LOG-007).
pub struct GrokToken(Zeroizing<String>);

impl GrokToken {
    /// The text, for the `Authorization` header of the one billing request only.
    #[must_use]
    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for GrokToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("GrokToken(..)")
    }
}

/// The text is wiped as soon as it is read, also when a later field of the entry fails.
impl<'de> Deserialize<'de> for GrokToken {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|text| Self(Zeroizing::new(text)))
    }
}

/// The token and the account of the grok.com sign-in. Its `Debug` shows no field (LOG-007).
pub struct GrokSignIn {
    token: GrokToken,
    identifier: String,
    address: Option<Address>,
}

impl GrokSignIn {
    /// The sign-in of the bytes of `auth.json`, when its token has not expired at `now`. The
    /// identifier of the account is its `user_id`, else its `email` in lower case: never the
    /// token.
    ///
    /// # Errors
    /// [`SignInError`] when the file has no usable grok.com sign-in.
    pub fn parse(bytes: &[u8], now: DateTime<Utc>) -> Result<Self, SignInError> {
        let file: SignInFile =
            serde_json::from_slice(bytes).map_err(|_| SignInError::Unreadable)?;
        let entry = file.grok_com.ok_or(SignInError::NoSignIn)?;
        let token = entry
            .key
            .filter(|token| is_header_token(token.reveal()))
            .ok_or(SignInError::NoToken)?;
        if entry
            .expires_at
            .as_ref()
            .and_then(expiry)
            .is_some_and(|expires| expires <= now)
        {
            return Err(SignInError::Expired);
        }
        let email = entry.email.as_ref().and_then(text);
        let identifier = entry
            .user_id
            .as_ref()
            .and_then(text)
            .map(str::to_owned)
            .or_else(|| email.map(str::to_lowercase))
            .ok_or(SignInError::NoAccount)?;
        Ok(Self {
            token,
            identifier,
            address: email.and_then(Address::parse),
        })
    }

    #[must_use]
    pub const fn token(&self) -> &GrokToken {
        &self.token
    }

    /// The identifier that Grok gives the account, for its account key only (AIS-022).
    #[must_use]
    pub fn identifier(&self) -> &str {
        &self.identifier
    }

    /// The email address of the account, when the sign-in gives one of the K8 form.
    #[must_use]
    pub const fn address(&self) -> Option<&Address> {
        self.address.as_ref()
    }
}

impl fmt::Debug for GrokSignIn {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("GrokSignIn(..)")
    }
}

#[derive(Deserialize)]
struct SignInFile {
    /// The entry of the browser sign-in at grok.com, as Grok names it.
    #[serde(rename = "https://accounts.x.ai/sign-in")]
    grok_com: Option<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    key: Option<GrokToken>,
    user_id: Option<Value>,
    email: Option<Value>,
    expires_at: Option<Value>,
}

/// 1 to [`MAX_TOKEN`] bytes of visible ASCII: a header value with no space, line feed or other
/// control character.
fn is_header_token(token: &str) -> bool {
    (1..=MAX_TOKEN).contains(&token.len()) && token.bytes().all(|byte| byte.is_ascii_graphic())
}

/// A text of 1 to [`MAX_IDENTIFIER`] bytes with no control character, trimmed.
fn text(value: &Value) -> Option<&str> {
    let text = value.as_str()?.trim();
    ((1..=MAX_IDENTIFIER).contains(&text.len()) && !text.chars().any(char::is_control))
        .then_some(text)
}

/// An RFC 3339 time, or a number of seconds or milliseconds from 1970; `None` for another form,
/// which does not stop the request (Grok then refreshes or refuses the token itself).
fn expiry(value: &Value) -> Option<DateTime<Utc>> {
    if let Some(text) = value.as_str() {
        return DateTime::parse_from_rfc3339(text)
            .ok()
            .map(|at| at.with_timezone(&Utc));
    }
    let number = value.as_f64().filter(|number| number.is_finite())?;
    let millis = if number <= LARGEST_SECONDS {
        number * 1000.0
    } else {
        number
    };
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a finite time in milliseconds is far inside i64; from_timestamp_millis bounds it"
    )]
    DateTime::from_timestamp_millis(millis as i64)
}
