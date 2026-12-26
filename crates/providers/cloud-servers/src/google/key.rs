//! The key file of a service account, and the signed text that gets a token for it:
//! `https://developers.google.com/identity/protocols/oauth2/service-account`.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, TimeDelta, Utc};
use ring::{
    rand::SystemRandom,
    signature::{RSA_PKCS1_SHA256, RsaKeyPair},
};
use rustls_pki_types::{PrivatePkcs8KeyDer, pem::PemObject as _};
use serde::Deserialize;
use serde_json::json;
use zeroize::Zeroizing;

use crate::{Caller, ProviderError, rest::part, token};

/// The file names an address of its own for this. It is not used, because it comes from outside.
const TOKENS: &str = "https://oauth2.googleapis.com/token";
/// To read and change servers, and to read the public price list.
const SCOPES: &str = "https://www.googleapis.com/auth/compute https://www.googleapis.com/auth/cloud-billing.readonly";
/// The clock of the hub can be a little ahead of the one of Google.
const ISSUED_BEFORE: TimeDelta = TimeDelta::seconds(60);
const VALID_FOR: TimeDelta = TimeDelta::minutes(30);

#[derive(Deserialize)]
struct File {
    #[serde(rename = "type")]
    kind: String,
    project_id: String,
    private_key_id: String,
    private_key: Zeroizing<String>,
    client_email: String,
}

/// No `Debug`: it holds the private key.
pub struct Key {
    pub project: String,
    id: String,
    email: String,
    pair: RsaKeyPair,
}

impl Key {
    /// `None` for a text that is not the key file of a service account.
    pub fn read(text: &str) -> Option<Self> {
        let file: File = serde_json::from_str(text).ok()?;
        if file.kind != "service_account" || part(&file.project_id).is_err() {
            return None;
        }
        let der = PrivatePkcs8KeyDer::from_pem_slice(file.private_key.as_bytes()).ok()?;
        Some(Self {
            project: file.project_id,
            id: file.private_key_id,
            email: file.client_email,
            pair: RsaKeyPair::from_pkcs8(der.secret_pkcs8_der()).ok()?,
        })
    }

    pub async fn token(&self, caller: &dyn Caller) -> Result<Zeroizing<String>, ProviderError> {
        let assertion = self.assertion(caller.now())?;
        let fields = [
            ("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"),
            ("assertion", assertion.as_str()),
        ];
        token::granted(caller, TOKENS.to_owned(), &fields).await
    }

    fn assertion(&self, now: DateTime<Utc>) -> Result<Zeroizing<String>, ProviderError> {
        let header = json!({ "alg": "RS256", "typ": "JWT", "kid": self.id });
        let claims = json!({
            "iss": self.email, "scope": SCOPES, "aud": TOKENS,
            "iat": (now - ISSUED_BEFORE).timestamp(), "exp": (now + VALID_FOR).timestamp(),
        });
        let [header, claims] =
            [header, claims].map(|part| URL_SAFE_NO_PAD.encode(part.to_string()));
        let signed = format!("{header}.{claims}");
        let mut signature = vec![0; self.pair.public().modulus_len()];
        (self.pair)
            .sign(
                &RSA_PKCS1_SHA256,
                &SystemRandom::new(),
                signed.as_bytes(),
                &mut signature,
            )
            .map_err(|_| ProviderError::SignIn)?;
        let signature = URL_SAFE_NO_PAD.encode(signature);
        Ok(Zeroizing::new(format!("{signed}.{signature}")))
    }
}
