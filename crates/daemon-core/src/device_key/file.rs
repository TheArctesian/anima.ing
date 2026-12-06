//! A device key of kind `file`: an ES256 key whose private part is a PKCS#8 document that the
//! daemon keeps in its folder (K10 Section 15.3). The PKCS#8 bytes wipe on drop and have no
//! `Debug` (LOG-007).

use ring::{
    rand::SystemRandom,
    signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair as _},
};
use zeroize::Zeroizing;

use super::{PublicKey, Signature};

pub struct FileKey {
    pair: EcdsaKeyPair,
    pkcs8: Zeroizing<Vec<u8>>,
    random: SystemRandom,
}

impl FileKey {
    /// A new key from the random source of the system; `None` when that source fails.
    #[must_use]
    pub fn generate() -> Option<Self> {
        let random = SystemRandom::new();
        let document =
            EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &random).ok()?;
        Self::from_pkcs8(document.as_ref())
    }

    /// The key of a PKCS#8 document of a P-256 key, else `None`.
    #[must_use]
    pub fn from_pkcs8(bytes: &[u8]) -> Option<Self> {
        let random = SystemRandom::new();
        let pair =
            EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, bytes, &random).ok()?;
        Some(Self {
            pair,
            pkcs8: Zeroizing::new(bytes.to_vec()),
            random,
        })
    }

    /// The bytes to keep: the private part. They never go to the hub or to a log.
    #[must_use]
    pub fn pkcs8(&self) -> &[u8] {
        &self.pkcs8
    }

    /// The public part.
    ///
    /// # Panics
    /// Never: ring gives an uncompressed P-256 point.
    #[must_use]
    pub fn public(&self) -> PublicKey {
        PublicKey::from_point(self.pair.public_key().as_ref())
            .expect("ring gives an uncompressed P-256 point")
    }

    /// The ES256 signature of `message`; `None` when the random source fails.
    #[must_use]
    pub fn sign(&self, message: &[u8]) -> Option<Signature> {
        let signed = self.pair.sign(&self.random, message).ok()?;
        Some(Signature(signed.as_ref().try_into().ok()?))
    }
}
