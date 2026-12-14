//! The public part of a device key: an ES256 key as its DER `SubjectPublicKeyInfo`, its key
//! identifier, and the check of a signature (K10 Sections 15.2 and 15.4).

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::signature::{ECDSA_P256_SHA256_FIXED, UnparsedPublicKey};
use sha2::{Digest as _, Sha256};

/// The DER of a P-256 `SubjectPublicKeyInfo` before its 65-byte uncompressed point: the
/// algorithm `id-ecPublicKey` with the curve `prime256v1`, then the bit string of the point.
const SPKI_PREFIX: [u8; 26] = [
    0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x08, 0x2a,
    0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00,
];

/// The length of an uncompressed P-256 point: `0x04`, then x and y.
const POINT_BYTES: usize = 65;

/// An ES256 signature: r and s, 32 bytes each, big-endian (the JOSE form).
pub const SIGNATURE_BYTES: usize = 64;

/// An ES256 signature as the header and a proof carry it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Signature(pub [u8; SIGNATURE_BYTES]);

impl Signature {
    /// The 86 base64url characters of the signature, with no padding.
    #[must_use]
    pub fn encode(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0)
    }

    /// Exactly 64 bytes of canonical base64url with no padding, else `None`.
    #[must_use]
    pub fn decode(text: &str) -> Option<Self> {
        let bytes = URL_SAFE_NO_PAD.decode(text).ok()?;
        Some(Self(bytes.try_into().ok()?))
    }
}

/// The identifier of a key: the base64url, with no padding, of the SHA-256 of its DER
/// `SubjectPublicKeyInfo` (K10 Section 15.4). 43 characters.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyId(String);

impl KeyId {
    /// The 43 characters of a key identifier, else `None`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = URL_SAFE_NO_PAD.decode(text).ok()?;
        (bytes.len() == 32).then(|| Self(text.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for KeyId {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(&self.0)
    }
}

/// The public part of an ES256 key. Only a P-256 key in the one DER form is accepted, so each
/// key has one spelling and one identifier.
#[derive(Clone, PartialEq, Eq)]
pub struct PublicKey {
    der: Vec<u8>,
}

impl std::fmt::Debug for PublicKey {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_tuple("PublicKey").field(&self.id().0).finish()
    }
}

impl PublicKey {
    /// The key whose DER `SubjectPublicKeyInfo` is `der`; `None` for any other form. A point
    /// that is not on the curve passes here and fails each check of a signature.
    #[must_use]
    pub fn from_der(der: &[u8]) -> Option<Self> {
        let point = der.strip_prefix(&SPKI_PREFIX)?;
        (point.len() == POINT_BYTES && point[0] == 0x04).then(|| Self { der: der.to_vec() })
    }

    /// The key of an uncompressed point (`0x04`, x, y), as a TPM or the Secure Enclave gives it.
    #[must_use]
    pub fn from_point(point: &[u8]) -> Option<Self> {
        let mut der = SPKI_PREFIX.to_vec();
        der.extend_from_slice(point);
        Self::from_der(&der)
    }

    /// The base64url of the DER, with no padding: the `public` member of a key (K8 Section 12).
    #[must_use]
    pub fn encode(&self) -> String {
        URL_SAFE_NO_PAD.encode(&self.der)
    }

    /// The key of a `public` member, else `None`.
    #[must_use]
    pub fn decode(text: &str) -> Option<Self> {
        Self::from_der(&URL_SAFE_NO_PAD.decode(text).ok()?)
    }

    #[must_use]
    pub fn der(&self) -> &[u8] {
        &self.der
    }

    #[must_use]
    pub fn id(&self) -> KeyId {
        KeyId(URL_SAFE_NO_PAD.encode(Sha256::digest(&self.der)))
    }

    /// Whether `signature` is this key's ES256 signature of `message`.
    #[must_use]
    pub fn verifies(&self, message: &[u8], signature: &Signature) -> bool {
        let point = &self.der[SPKI_PREFIX.len()..];
        UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, point)
            .verify(message, &signature.0)
            .is_ok()
    }
}
