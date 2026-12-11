//! The mutual proof of the channel (K12 Section 4.2). The hub sends a new 32-byte challenge; the
//! runner answers with its own 32-byte nonce and
//! `HMAC-SHA256(token, "anima-runner/1 runner" ‖ challenge ‖ nonce)`; the hub answers with
//! `HMAC-SHA256(token, "anima-runner/1 hub" ‖ nonce ‖ challenge)`. Each side compares in constant
//! time. The token never crosses the channel.
//!
//! None of these types has `Debug`, `Display` or `Clone` (LOG-007): the token, a challenge, a
//! nonce and a proof go to no log, no error text and no `Debug` output.

use base64::{Engine as _, engine::general_purpose::STANDARD};
use hmac::{Hmac, KeyInit as _, Mac as _};
use sha2::Sha256;
use subtle::ConstantTimeEq as _;
use zeroize::Zeroizing;

const RUNNER_LABEL: &[u8] = b"anima-runner/1 runner";
const HUB_LABEL: &[u8] = b"anima-runner/1 hub";

/// The size of the token, a challenge, a nonce and a proof.
pub const SIZE: usize = 32;

/// Why the token file was refused. Fixed words: never a byte of the file.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum TokenError {
    #[error("the runner token is not standard base64")]
    NotBase64,
    #[error("the runner token is not 32 bytes")]
    Size,
}

/// The runner token of the deployment: 32 bytes, in base64 in its file (K12 Section 2.3).
pub struct Token(Zeroizing<[u8; SIZE]>);

impl Token {
    /// The token from the text of its file; white space around it is ignored.
    ///
    /// # Errors
    /// [`TokenError`] when the text is not the base64 of exactly 32 bytes.
    pub fn from_file_text(text: &[u8]) -> Result<Self, TokenError> {
        let decoded = Zeroizing::new(
            STANDARD
                .decode(text.trim_ascii())
                .map_err(|_| TokenError::NotBase64)?,
        );
        let mut bytes = Zeroizing::new([0_u8; SIZE]);
        if decoded.len() != SIZE {
            return Err(TokenError::Size);
        }
        bytes.copy_from_slice(&decoded);
        Ok(Self(bytes))
    }

    fn mac(&self, label: &[u8], first: &[u8; SIZE], second: &[u8; SIZE]) -> Proof {
        let mut mac =
            Hmac::<Sha256>::new_from_slice(&*self.0).expect("HMAC takes a key of any length");
        mac.update(label);
        mac.update(first);
        mac.update(second);
        Proof(mac.finalize().into_bytes().into())
    }

    /// The proof of the runner for `challenge` and its own `nonce`.
    #[must_use]
    pub fn runner_proof(&self, challenge: &Challenge, nonce: &Nonce) -> Proof {
        self.mac(RUNNER_LABEL, &challenge.0, &nonce.0)
    }

    /// The proof of the hub for the `nonce` of the runner and its own `challenge`.
    #[must_use]
    pub fn hub_proof(&self, nonce: &Nonce, challenge: &Challenge) -> Proof {
        self.mac(HUB_LABEL, &nonce.0, &challenge.0)
    }
}

/// 32 bytes, new for each use.
macro_rules! fresh_bytes {
    ($name:ident, $what:literal) => {
        #[doc = $what]
        pub struct $name([u8; SIZE]);

        impl $name {
            /// New bytes from the OS random source.
            ///
            /// # Errors
            /// The OS random source failed.
            pub fn random() -> Result<Self, getrandom::Error> {
                let mut bytes = [0_u8; SIZE];
                getrandom::fill(&mut bytes)?;
                Ok(Self(bytes))
            }

            /// The value from known bytes, for a test.
            #[must_use]
            pub const fn from_bytes(bytes: [u8; SIZE]) -> Self {
                Self(bytes)
            }
        }

        impl Base64Bytes for $name {
            fn bytes(&self) -> &[u8; SIZE] {
                &self.0
            }

            fn from_decoded(bytes: [u8; SIZE]) -> Self {
                Self(bytes)
            }
        }
    };
}

fresh_bytes!(Challenge, "The challenge of the hub for one connection.");
fresh_bytes!(Nonce, "The nonce of the runner for one connection.");

/// A proof of one side.
pub struct Proof([u8; SIZE]);

impl Proof {
    /// Whether two proofs are equal, in constant time.
    #[must_use]
    pub fn matches(&self, other: &Self) -> bool {
        self.0.ct_eq(&other.0).into()
    }
}

impl Base64Bytes for Proof {
    fn bytes(&self) -> &[u8; SIZE] {
        &self.0
    }

    fn from_decoded(bytes: [u8; SIZE]) -> Self {
        Self(bytes)
    }
}

/// A value that crosses the channel as the standard base64 of exactly 32 bytes.
pub trait Base64Bytes: Sized {
    fn bytes(&self) -> &[u8; SIZE];
    fn from_decoded(bytes: [u8; SIZE]) -> Self;
}

/// The serde form of a [`Base64Bytes`] value: a string that must decode to exactly 32 bytes.
pub mod base64_bytes {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    use serde::{Deserialize as _, Deserializer, Serializer, de::Error as _};
    use zeroize::Zeroizing;

    use super::{Base64Bytes, SIZE};

    /// # Errors
    /// Never for a string serializer.
    pub fn serialize<S: Serializer, T: Base64Bytes>(
        value: &T,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&Zeroizing::new(STANDARD.encode(value.bytes())))
    }

    /// # Errors
    /// The value is not a string of the base64 of 32 bytes; the error names no byte.
    pub fn deserialize<'de, D: Deserializer<'de>, T: Base64Bytes>(
        deserializer: D,
    ) -> Result<T, D::Error> {
        let text = Zeroizing::new(String::deserialize(deserializer)?);
        let decoded = Zeroizing::new(
            STANDARD
                .decode(text.as_bytes())
                .map_err(|_| D::Error::custom("not base64"))?,
        );
        let bytes: [u8; SIZE] = decoded
            .as_slice()
            .try_into()
            .map_err(|_| D::Error::custom("not 32 bytes"))?;
        Ok(T::from_decoded(bytes))
    }
}

#[cfg(test)]
mod tests;
