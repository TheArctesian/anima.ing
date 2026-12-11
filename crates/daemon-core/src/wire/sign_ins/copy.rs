//! The request of the hub for the sign-in of one program, and the one copy of the node (K8
//! Sections 14.3 to 14.5). A request names a program only: no path, user or account.

use std::fmt;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, Error as _, IgnoredAny, MapAccess, Visitor},
};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::report::is_program_word;

/// The largest login file that a node copies (K8 Section 14.4, step 5).
pub const MAX_SIGN_IN_BYTES: usize = 64 * 1024;

/// The body limit of `POST /daemon/v1/sign-ins/copy` (K8 Section 14): the base64 of
/// [`MAX_SIGN_IN_BYTES`] and its frame.
pub const MAX_SIGN_IN_COPY: usize = 96 * 1024;

/// The body of `POST /daemon/v1/sign-ins/requests`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignInRequestsPoll {
    pub device: Uuid,
}

/// The `200` answer of `POST /daemon/v1/sign-ins/requests`: exactly one request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignInRequests {
    pub requests: Vec<SignInRequest>,
}

/// One request of a person. `request` is a capability for 20 seconds: never logged (LOG-007).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignInRequest {
    pub request: Uuid,
    pub program: String,
}

impl fmt::Debug for SignInRequest {
    /// The program only: the request is a capability.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("SignInRequest")
            .field("program", &self.program)
            .finish_non_exhaustive()
    }
}

/// What the node did with a request (K8 Section 14.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignInCopyState {
    Sent,
    Off,
    Unsupported,
    Missing,
    Refused,
    TooLarge,
    Unreadable,
}

/// The body of `POST /daemon/v1/sign-ins/copy`. `signIn` is present exactly with `sent`.
#[derive(Serialize, Deserialize)]
pub struct SignInCopy {
    pub device: Uuid,
    pub request: Uuid,
    pub program: String,
    pub state: SignInCopyState,
    #[serde(
        rename = "signIn",
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "write_text",
        deserialize_with = "read_text"
    )]
    pub sign_in: Option<SignInText>,
}

impl SignInCopy {
    /// The copy of `bytes` for `request`.
    #[must_use]
    pub fn sent(device: Uuid, request: &SignInRequest, bytes: &SignInBytes) -> Self {
        Self {
            device,
            request: request.request,
            program: request.program.clone(),
            state: SignInCopyState::Sent,
            sign_in: Some(bytes.to_text()),
        }
    }

    /// The answer to `request` with `state` and no sign-in.
    #[must_use]
    pub fn declined(device: Uuid, request: &SignInRequest, state: SignInCopyState) -> Self {
        Self {
            device,
            request: request.request,
            program: request.program.clone(),
            state,
            sign_in: None,
        }
    }

    /// K8 Section 14.5: a program word, and a sign-in exactly with `sent`. The bytes themselves
    /// are checked by [`SignInText::decode`].
    #[must_use]
    pub fn fits(&self) -> bool {
        is_program_word(&self.program)
            && self.sign_in.is_some() == (self.state == SignInCopyState::Sent)
    }
}

/// The plain bytes of one login file: 1 to [`MAX_SIGN_IN_BYTES`], wiped on drop.
pub struct SignInBytes(Zeroizing<Vec<u8>>);

impl SignInBytes {
    /// `None` for no byte or more than [`MAX_SIGN_IN_BYTES`].
    #[must_use]
    pub fn new(bytes: Zeroizing<Vec<u8>>) -> Option<Self> {
        (1..=MAX_SIGN_IN_BYTES)
            .contains(&bytes.len())
            .then_some(Self(bytes))
    }

    /// For the seal of the hub only; never logged (LOG-007).
    #[must_use]
    pub fn expose(&self) -> &[u8] {
        &self.0
    }

    /// The bytes, moved out with no copy, for a store that wipes them in its turn.
    #[must_use]
    pub fn into_bytes(mut self) -> Vec<u8> {
        std::mem::take(&mut *self.0)
    }

    /// The standard base64 of the bytes, made in a buffer that never moves.
    #[must_use]
    pub fn to_text(&self) -> SignInText {
        let length = base64::encoded_len(self.0.len(), true).unwrap_or_default();
        let mut text = Zeroizing::new(String::with_capacity(length));
        STANDARD.encode_string(&*self.0, &mut text);
        SignInText(text)
    }
}

/// The standard base64 of a sign-in, as the body carries it; wiped on drop.
pub struct SignInText(Zeroizing<String>);

impl SignInText {
    /// The bytes that the text spells: `None` for text that is not standard base64 or not 1 to
    /// [`MAX_SIGN_IN_BYTES`] bytes. Nothing of the text is kept on a failure.
    #[must_use]
    pub fn decode(&self) -> Option<SignInBytes> {
        if self.0.len() > base64::encoded_len(MAX_SIGN_IN_BYTES, true)? {
            return None;
        }
        let mut bytes = Zeroizing::new(Vec::with_capacity(self.0.len() / 4 * 3 + 3));
        STANDARD.decode_vec(self.0.as_bytes(), &mut bytes).ok()?;
        SignInBytes::new(bytes)
    }
}

#[expect(
    clippy::ref_option,
    reason = "serde's serialize_with gives the field by reference"
)]
fn write_text<S: Serializer>(text: &Option<SignInText>, out: S) -> Result<S::Ok, S::Error> {
    match text {
        Some(text) => out.serialize_str(&text.0),
        None => out.serialize_none(),
    }
}

/// The error never holds the text.
fn read_text<'de, D: Deserializer<'de>>(input: D) -> Result<Option<SignInText>, D::Error> {
    let text: Option<String> =
        Option::deserialize(input).map_err(|_| D::Error::custom("signIn"))?;
    Ok(text.map(|text| SignInText(Zeroizing::new(text))))
}

/// Whether `bytes` are UTF-8 and one JSON object (K8 Section 14.4, step 6). No member is read or
/// kept: each key and value is skipped.
#[must_use]
pub fn is_one_object(bytes: &[u8]) -> bool {
    std::str::from_utf8(bytes).is_ok() && serde_json::from_slice::<Object>(bytes).is_ok()
}

/// One JSON object whose members are skipped.
struct Object;

impl<'de> Deserialize<'de> for Object {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_map(ObjectVisitor)
    }
}

struct ObjectVisitor;

impl<'de> Visitor<'de> for ObjectVisitor {
    type Value = Object;

    fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("one JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Object, A::Error> {
        while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
        Ok(Object)
    }

    fn visit_unit<E: de::Error>(self) -> Result<Object, E> {
        Err(E::custom("not an object"))
    }
}
