//! The values of a run that must never reach a log (LOG-007, K12 Sections 5.4 and 7.2): the plain
//! sign-in, the git token, the prompt and the codes of a sign-in of the hub. None of these types has `Debug`, `Display`, `Clone` or
//! `Serialize`; each wipes its bytes on drop. A message that holds one writes it through the
//! `serialize_with` functions of this module, into a frame buffer that is itself wiped.

use std::fmt;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{
    Deserialize as _, Deserializer, Serializer,
    de::{Error as _, IgnoredAny, MapAccess, Visitor},
};
use zeroize::Zeroizing;

/// The largest plain sign-in: 64 KiB (K12 Section 5.2, K8 Section 14.4).
pub const SIGN_IN_LARGEST: usize = 64 * 1024;
/// The largest API key of a vendor (THR-344).
pub const API_KEY_LARGEST: usize = 4 * 1024;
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

/// Whether `bytes` are an API key: 1 byte to 4 KiB of printable ASCII, so a key can never add a line or an
/// end to the place where its program reads it.
#[must_use]
pub fn is_api_key(bytes: &[u8]) -> bool {
    (1..=API_KEY_LARGEST).contains(&bytes.len())
        && bytes.iter().all(|byte| matches!(byte, b' '..=b'~'))
}

/// Whether `bytes` are one JSON object, as a login file of an agent program is (K12 Section 8.2,
/// K8 Section 14.4 step 6). Each member is skipped, never kept, so the check leaves no copy of a
/// value of the sign-in in memory that is not wiped. Text after the object, an array, a number or
/// bytes that are not UTF-8 give `false`.
#[must_use]
pub fn one_object(bytes: &[u8]) -> bool {
    serde_json::from_slice::<Object>(bytes).is_ok()
}

/// One JSON object whose members are skipped.
struct Object;

impl<'de> serde::Deserialize<'de> for Object {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(ObjectVisitor)
    }
}

struct ObjectVisitor;

impl<'de> Visitor<'de> for ObjectVisitor {
    type Value = Object;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("one object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Object, A::Error> {
        while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
        Ok(Object)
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

/// The largest code of a sign-in of the hub (K12 Section 8.4).
pub const LOGIN_CODE_LARGEST: usize = 1024;

/// A code of a sign-in of the hub (K12 Section 8.4): the one that a vendor shows to a person, or
/// the one that the program shows for the page of the vendor. One line of plain characters.
pub struct LoginCode(Zeroizing<String>);

impl LoginCode {
    /// Takes the code, or `None` when it is empty, over 1,024 characters or holds a character
    /// other than `A-Z a-z 0-9 _ . ~ # -`, so it can never add a line to the input of a program.
    #[must_use]
    pub fn new(text: Zeroizing<String>) -> Option<Self> {
        ((1..=LOGIN_CODE_LARGEST).contains(&text.len())
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_.~#-".contains(&b)))
        .then_some(Self(text))
    }

    /// The code. Never log, print or keep a copy of it.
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

/// The serde form of a [`LoginCode`]: a string.
pub mod login_code_text {
    use super::{Deserializer, LoginCode, Serializer, Zeroizing, owned_text};

    /// # Errors
    /// Never for a string serializer.
    pub fn serialize<S: Serializer>(value: &LoginCode, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(value.expose())
    }

    /// # Errors
    /// Not a string of 1 to 1,024 plain characters.
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<LoginCode, D::Error> {
        let text: Zeroizing<String> = owned_text(deserializer)?;
        LoginCode::new(text).ok_or_else(|| serde::de::Error::custom("login code"))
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

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::one_object;

    #[test]
    fn k12_8_2_a_login_file_is_one_json_object() {
        for good in [
            &b"{}"[..],
            b"{\"tokens\":{\"refresh\":\"x\"}}",
            b" {\"a\":[1,2]} \n",
        ] {
            assert!(one_object(good), "{good:?}");
        }
        for bad in [
            &b""[..],
            b"[]",
            b"1",
            b"\"x\"",
            b"null",
            b"{} {}",
            b"{\"a\":1",
            b"\xff{}",
            b"{\"a\":1}x",
        ] {
            assert!(!one_object(bad), "{bad:?}");
        }
    }

    #[test]
    fn k12_8_2_a_deep_nesting_is_checked_without_a_crash() {
        // The members are skipped without recursion, so a deep value cannot exhaust the stack.
        let deep = format!("{{\"a\":{}{}}}", "[".repeat(100_000), "]".repeat(100_000));
        assert!(one_object(deep.as_bytes()));
        let open = format!("{{\"a\":{}", "[".repeat(100_000));
        assert!(!one_object(open.as_bytes()));
    }

    proptest! {
        #[test]
        fn k12_8_2_any_bytes_give_an_answer_and_no_panic(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
            let _ = one_object(&bytes);
        }
    }
}
