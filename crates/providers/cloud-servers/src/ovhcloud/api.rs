//! The signed calls of the `OVHcloud` API.

use std::{fmt::Write as _, sync::OnceLock};

use serde::de::DeserializeOwned;
use serde_json::Value;
use sha1::{Digest as _, Sha1};
use zeroize::Zeroizing;

use crate::{Answer, Call, Caller, Credentials, Method, ProviderError, rest::decoded};

/// Reads are asked at most this many times when the provider has a fault.
const READS: u8 = 3;

pub struct Api<'a> {
    pub credentials: Credentials,
    caller: &'a dyn Caller,
    /// How many seconds the clock of `OVHcloud` is ahead of ours. It refuses a signature with a
    /// time that is too far from its own.
    ahead: OnceLock<i64>,
}

impl<'a> Api<'a> {
    pub const fn new(credentials: Credentials, caller: &'a dyn Caller) -> Self {
        Self {
            credentials,
            caller,
            ahead: OnceLock::new(),
        }
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, ProviderError> {
        let mut answer = self.signed(Method::Get, path, None).await;
        for _ in 1..READS {
            if !matches!(answer, Err(ProviderError::Unavailable)) {
                break;
            }
            answer = self.signed(Method::Get, path, None).await;
        }
        decoded(&answer?)
    }

    /// Sent once: a second order would be a second bill.
    pub async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &Value,
    ) -> Result<T, ProviderError> {
        decoded(&self.signed(Method::Post, path, Some(body)).await?)
    }

    pub async fn delete(&self, path: &str) -> Result<(), ProviderError> {
        match self.signed(Method::Delete, path, None).await {
            Ok(_) | Err(ProviderError::NotFound) => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// A read that needs no keys, so none are sent.
    pub async fn open<T: DeserializeOwned>(&self, path: &str) -> Result<T, ProviderError> {
        let call = Call::new(Method::Get, self.url(path)).header("accept", "application/json");
        decoded(&self.answered(call).await?)
    }

    pub fn endpoint(&self) -> &str {
        self.credentials.get("endpoint").unwrap_or_default()
    }

    fn url(&self, path: &str) -> String {
        let base = match self.endpoint() {
            "ovh-ca" => "https://ca.api.ovh.com/1.0",
            "ovh-us" => "https://api.us.ovhcloud.com/1.0",
            _ => "https://eu.api.ovh.com/1.0",
        };
        format!("{base}/{path}")
    }

    fn key(&self, name: &str) -> &str {
        self.credentials.get(name).unwrap_or_default()
    }

    async fn time(&self) -> Result<i64, ProviderError> {
        let ahead = if let Some(ahead) = self.ahead.get() {
            *ahead
        } else {
            let theirs: i64 = self.open("auth/time").await?;
            let ahead = theirs.saturating_sub(self.caller.now().timestamp());
            *self.ahead.get_or_init(|| ahead)
        };
        Ok(self.caller.now().timestamp().saturating_add(ahead))
    }

    async fn signed(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Answer, ProviderError> {
        let time = self.time().await?;
        let url = self.url(path);
        let body = body.map(|body| Zeroizing::new(body.to_string()));
        let consumer = self.key("consumer_key");
        let text = Zeroizing::new(format!(
            "{}+{consumer}+{}+{url}+{}+{time}",
            self.key("application_secret"),
            verb(method),
            body.as_ref().map_or("", |body| body.as_str()),
        ));
        let mut call = Call::new(method, url)
            .header("accept", "application/json")
            .header("x-ovh-application", self.key("application_key"))
            .header("x-ovh-consumer", consumer)
            .header("x-ovh-timestamp", time.to_string())
            .header("x-ovh-signature", signature(&text));
        if let Some(body) = body {
            call = call.body("application/json", body.as_bytes().to_vec());
        }
        self.answered(call).await
    }

    async fn answered(&self, call: Call) -> Result<Answer, ProviderError> {
        let answer = self.caller.send(call).await;
        let answer = answer.map_err(|_| ProviderError::Unavailable)?;
        if (200..300).contains(&answer.status) {
            return Ok(answer);
        }
        let body: Value = serde_json::from_slice(&answer.body).unwrap_or_default();
        Err(match body["errorCode"].as_str() {
            // These come with a 400 or a 403, which would read as a fault of the request.
            Some("INVALID_KEY" | "INVALID_CREDENTIAL" | "NOT_CREDENTIAL" | "INVALID_SIGNATURE") => {
                ProviderError::SignIn
            }
            Some("QUERY_TIME_OUT") => ProviderError::Unavailable,
            _ => ProviderError::of(answer.status, body["message"].as_str()),
        })
    }
}

const fn verb(method: Method) -> &'static str {
    match method {
        Method::Get => "GET",
        Method::Post => "POST",
        Method::Put => "PUT",
        Method::Patch => "PATCH",
        Method::Delete => "DELETE",
    }
}

fn signature(text: &str) -> String {
    let mut signature = "$1$".to_owned();
    for byte in Sha1::digest(text.as_bytes()) {
        let _ = write!(signature, "{byte:02x}");
    }
    signature
}
