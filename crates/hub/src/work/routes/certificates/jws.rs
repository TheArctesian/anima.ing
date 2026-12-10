//! The account key of the hub at the ACME authority and its signed requests (RFC 8555 Section
//! 6.2, RFC 7515, RFC 7638): ES256 with a P-256 key. The key has no `Debug` and leaves this type
//! only as its sealed PKCS#8 form (LOG-007).

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::{
    rand::SystemRandom,
    signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair as _},
};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use crate::fleet::credentials::Secret;

/// Why an account key cannot be made, read or used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the ACME account key cannot be made, read or used")]
pub struct KeyError;

/// The P-256 key of the account of the hub.
pub struct AccountKey {
    pair: EcdsaKeyPair,
    pkcs8: Secret,
}

/// Who signs a request: a new account shows its key, a known account names its address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signer<'a> {
    Jwk,
    Kid(&'a str),
}

/// The protected header of one request, before it is signed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header<'a> {
    pub signer: Signer<'a>,
    pub nonce: &'a str,
    pub url: &'a str,
}

impl AccountKey {
    /// A new key from the random source of the system.
    ///
    /// # Errors
    /// [`KeyError`] when the system gives no random bytes.
    pub fn generate() -> Result<Self, KeyError> {
        let rng = SystemRandom::new();
        let document = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &rng)
            .map_err(|_| KeyError)?;
        Self::from_pkcs8(Secret::new(document.as_ref().to_vec()))
    }

    /// The key from its PKCS#8 form.
    ///
    /// # Errors
    /// [`KeyError`] when the bytes are not a P-256 key.
    pub fn from_pkcs8(pkcs8: Secret) -> Result<Self, KeyError> {
        let rng = SystemRandom::new();
        let pair =
            EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8.expose(), &rng)
                .map_err(|_| KeyError)?;
        Ok(Self { pair, pkcs8 })
    }

    /// The PKCS#8 form, to seal it. Callers must not log it.
    #[must_use]
    pub const fn pkcs8(&self) -> &Secret {
        &self.pkcs8
    }

    /// The public key as a JWK, its members in the order of RFC 7638.
    #[must_use]
    pub fn jwk(&self) -> Value {
        // An uncompressed P-256 point: the tag 4, then two coordinates of 32 bytes.
        let (x, y) = self.pair.public_key().as_ref()[1..].split_at(32);
        json!({
            "crv": "P-256",
            "kty": "EC",
            "x": URL_SAFE_NO_PAD.encode(x),
            "y": URL_SAFE_NO_PAD.encode(y),
        })
    }

    /// The thumbprint of the JWK (RFC 7638), the second part of a key authorization.
    #[must_use]
    pub fn thumbprint(&self) -> String {
        // The members are written in the order of `jwk`, which is the lexical order, with no
        // spaces, also when `serde_json` keeps the order of insertion.
        let canonical = self.jwk().to_string();
        URL_SAFE_NO_PAD.encode(Sha256::digest(canonical.as_bytes()))
    }

    /// The body of one request: the header and the payload signed together. `None` is the empty
    /// payload of a POST-as-GET (RFC 8555 Section 6.3).
    ///
    /// # Errors
    /// [`KeyError`] when the signature fails.
    pub fn sign(&self, header: Header<'_>, payload: Option<&Value>) -> Result<Vec<u8>, KeyError> {
        let mut protected = json!({ "alg": "ES256", "nonce": header.nonce, "url": header.url });
        match header.signer {
            Signer::Jwk => protected["jwk"] = self.jwk(),
            Signer::Kid(kid) => protected["kid"] = Value::from(kid),
        }
        let protected = URL_SAFE_NO_PAD.encode(protected.to_string());
        let payload = payload.map_or_else(String::new, |payload| {
            URL_SAFE_NO_PAD.encode(payload.to_string())
        });
        let input = format!("{protected}.{payload}");
        let signature = self
            .pair
            .sign(&SystemRandom::new(), input.as_bytes())
            .map_err(|_| KeyError)?;
        let body = json!({
            "protected": protected,
            "payload": payload,
            "signature": URL_SAFE_NO_PAD.encode(signature.as_ref()),
        });
        Ok(body.to_string().into_bytes())
    }
}

/// The key authorization of a challenge (RFC 8555 Section 8.1).
#[must_use]
pub fn key_authorization(token: &str, thumbprint: &str) -> String {
    format!("{token}.{thumbprint}")
}
