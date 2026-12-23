//! A JSON API with a token in `Authorization: Bearer`: Hetzner, `DigitalOcean` and Vultr.

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{Answer, Call, Caller, Method, ProviderError};

/// Reads are asked at most this many times when the provider has a fault.
const READS: u8 = 3;
/// More pages than any account has.
const MOST_PAGES: u32 = 50;

pub struct Rest<'a> {
    pub caller: &'a dyn Caller,
    /// With no slash at its end.
    pub base: &'static str,
    /// The sentence of the provider in the body of a refusal.
    pub said: fn(&Value) -> Option<&str>,
}

impl Rest<'_> {
    pub async fn get<T: DeserializeOwned>(
        &self,
        token: &str,
        path: &str,
    ) -> Result<T, ProviderError> {
        let mut answer = self.send(token, Method::Get, (path, None)).await;
        for _ in 1..READS {
            if !matches!(answer, Err(ProviderError::Unavailable)) {
                break;
            }
            answer = self.send(token, Method::Get, (path, None)).await;
        }
        decoded(&answer?)
    }

    /// Sent once: a second order would be a second bill.
    pub async fn post<T: DeserializeOwned>(
        &self,
        token: &str,
        (path, body): (&str, &Value),
    ) -> Result<T, ProviderError> {
        decoded(&self.send(token, Method::Post, (path, Some(body))).await?)
    }

    pub async fn delete(&self, token: &str, path: &str) -> Result<(), ProviderError> {
        match self.send(token, Method::Delete, (path, None)).await {
            Ok(_) | Err(ProviderError::NotFound) => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// Each page from 1 until `more` says that there is no next one.
    pub async fn pages<T: DeserializeOwned>(
        &self,
        token: &str,
        path: &str,
        more: fn(&T, u32) -> bool,
    ) -> Result<Vec<T>, ProviderError> {
        let joint = if path.contains('?') { '&' } else { '?' };
        let mut pages = Vec::new();
        for number in 1..=MOST_PAGES {
            let page: T = self
                .get(token, &format!("{path}{joint}page={number}"))
                .await?;
            let last = !more(&page, number);
            pages.push(page);
            if last {
                break;
            }
        }
        Ok(pages)
    }

    /// Each page of a list whose pages have no numbers, from the first until `next` names none.
    pub async fn cursor_pages<T: DeserializeOwned>(
        &self,
        token: &str,
        path: &str,
        next: fn(&T) -> Option<&str>,
    ) -> Result<Vec<T>, ProviderError> {
        let joint = if path.contains('?') { '&' } else { '?' };
        let mut pages = Vec::new();
        let mut address = path.to_owned();
        for _ in 0..MOST_PAGES {
            let page: T = self.get(token, &address).await?;
            let cursor = next(&page).filter(|cursor| !cursor.is_empty()).map(escaped);
            pages.push(page);
            let Some(cursor) = cursor else { break };
            address = format!("{path}{joint}cursor={cursor}");
        }
        Ok(pages)
    }

    async fn send(
        &self,
        token: &str,
        method: Method,
        (path, body): (&str, Option<&Value>),
    ) -> Result<Answer, ProviderError> {
        let mut call = Call::new(method, format!("{}/{path}", self.base))
            .header("authorization", format!("Bearer {token}"))
            .header("accept", "application/json");
        if let Some(body) = body {
            call = call.body("application/json", body.to_string().into_bytes());
        }
        let answer = self.caller.send(call).await;
        accepted(answer.map_err(|_| ProviderError::Unavailable)?, self.said)
    }
}

/// A text from outside as one value of a query.
fn escaped(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

/// The answer when its status is a success, otherwise the error that it means.
pub fn accepted(answer: Answer, said: fn(&Value) -> Option<&str>) -> Result<Answer, ProviderError> {
    if (200..300).contains(&answer.status) {
        return Ok(answer);
    }
    let body: Value = serde_json::from_slice(&answer.body).unwrap_or_default();
    Err(ProviderError::of(answer.status, said(&body)))
}

pub fn decoded<T: DeserializeOwned>(answer: &Answer) -> Result<T, ProviderError> {
    serde_json::from_slice(&answer.body).map_err(|_| ProviderError::Unexpected)
}

/// An identifier from outside as one part of a path, or an error that names no address.
pub fn part(id: &str) -> Result<&str, ProviderError> {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte);
    if !id.is_empty() && id.len() <= 200 && id.bytes().all(plain) && !id.starts_with('.') {
        Ok(id)
    } else {
        Err(ProviderError::NotFound)
    }
}
