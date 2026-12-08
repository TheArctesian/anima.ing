//! The values of a run that must never reach a log (LOG-007, K12 Sections 5.4 and 7.2): the plain
//! sign-in, the git token and the prompt. None of these types has `Debug`, `Display`, `Clone` or
//! `Serialize`; each wipes its bytes on drop. A message that holds one writes it through the
//! `serialize_with` functions of this module, into a frame buffer that is itself wiped.

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize as _, Deserializer, Serializer, de::Error as _};
use zeroize::Zeroizing;

/// The largest plain sign-in: 64 KiB (K12 Section 5.2, K8 Section 14.4).
pub const SIGN_IN_LARGEST: usize = 64 * 1024;
/// The largest git token: a GitHub installation token is about 40 characters.
pub const GIT_TOKEN_LARGEST: usize = 1024;
/// The largest prompt: 256 KiB (K12 Section 5.4).
pub const PROMPT_LARGEST: usize = 256 * 1024;

/// The plain login file of a program: 1 byte to 64 KiB.
pub struct SignIn(Zeroizing<Vec<u8>>);

impl SignIn {
    /// Takes the bytes, or gives them back wiped when they are empty or above 64 KiB.
    #[must_use]
    pub fn new(bytes: Zeroizing<Vec<u8>>) -> Option<Self> {
        (1..=SIGN_IN_LARGEST)
            .contains(&bytes.len())
            .then_some(Self(bytes))
    }

    /// The plain bytes. Never log, print or keep a copy of them.
    #[must_use]
    pub fn expose(&self) -> &[u8] {
        &self.0
    }
}

/// A GitHub installation token for one run (OD-THR158): visible ASCII, 1 to 1,024 bytes.
pub struct GitToken(Zeroizing<String>);

impl GitToken {
    /// Takes the token, or `None` when it is empty, too long or holds a byte that is not visible
    /// ASCII (so it can never break a line of the credential helper).
    #[must_use]
    pub fn new(text: Zeroizing<String>) -> Option<Self> {
        ((1..=GIT_TOKEN_LARGEST).contains(&text.len())
            && text.bytes().all(|b| b.is_ascii_graphic()))
        .then_some(Self(text))
    }

    /// The token. Never log, print or keep a copy of it.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

/// The first prompt of a run, which the hub composes (THR-263, THR-269); at most 256 KiB. The
/// runner gives it to the program and does not read it.
pub struct Prompt(Zeroizing<String>);

impl Prompt {
    #[must_use]
    pub fn new(text: Zeroizing<String>) -> Option<Self> {
        (text.len() <= PROMPT_LARGEST).then_some(Self(text))
    }

    /// The text. Never log it.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

/// The serde form of a [`SignIn`]: standard base64 of 1 to 65,536 bytes.
pub mod sign_in_base64 {
    use super::{Deserializer, Serializer, SignIn, Zeroizing, decode_base64, encode_base64};

    /// # Errors
    /// Never for a string serializer.
    pub fn serialize<S: Serializer>(value: &SignIn, serializer: S) -> Result<S::Ok, S::Error> {
        encode_base64(value.expose(), serializer)
    }

    /// # Errors
    /// Not a string of standard base64, or the bytes are empty or above 64 KiB.
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<SignIn, D::Error> {
        let bytes: Zeroizing<Vec<u8>> = decode_base64(deserializer)?;
        SignIn::new(bytes).ok_or_else(|| serde::de::Error::custom("sign-in size"))
    }
}

/// The serde form of a [`GitToken`]: a string.
pub mod git_token_text {
    use super::{Deserializer, GitToken, Serializer, Zeroizing, owned_text};

    /// # Errors
    /// Never for a string serializer.
    pub fn serialize<S: Serializer>(value: &GitToken, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(value.expose())
    }

    /// # Errors
    /// Not a string of visible ASCII of 1 to 1,024 bytes.
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<GitToken, D::Error> {
        let text: Zeroizing<String> = owned_text(deserializer)?;
        GitToken::new(text).ok_or_else(|| serde::de::Error::custom("git token"))
    }
}

/// The serde form of a [`Prompt`]: a string.
pub mod prompt_text {
    use super::{Deserializer, Prompt, Serializer, Zeroizing, owned_text};

    /// # Errors
    /// Never for a string serializer.
    pub fn serialize<S: Serializer>(value: &Prompt, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(value.expose())
    }

    /// # Errors
    /// Not a string, or above 256 KiB.
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Prompt, D::Error> {
        let text: Zeroizing<String> = owned_text(deserializer)?;
        Prompt::new(text).ok_or_else(|| serde::de::Error::custom("prompt size"))
    }
}

fn encode_base64<S: Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&Zeroizing::new(STANDARD.encode(bytes)))
}

fn decode_base64<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Zeroizing<Vec<u8>>, D::Error> {
    let text = owned_text(deserializer)?;
    STANDARD
        .decode(text.as_bytes())
        .map(Zeroizing::new)
        .map_err(|_| D::Error::custom("not base64"))
}

fn owned_text<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Zeroizing<String>, D::Error> {
    String::deserialize(deserializer).map(Zeroizing::new)
}
