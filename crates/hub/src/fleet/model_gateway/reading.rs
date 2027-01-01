//! The list of models that a provider gives for a key. It is also the check of the address at the
//! connection (MGW-020): [`Caller`] reaches public addresses only, connects to the address that it
//! checked and follows no redirect. Some providers give the list to anyone, so a list does not
//! prove that the key works.

use serde::{Deserialize, de::IgnoredAny};

use super::{
    connection::is_model,
    upstream::{KeyHeader, Upstream},
};
use crate::fleet::{
    cloud_servers::providers::{Call, Caller, Method},
    credentials::Secret,
};

/// The version of the API that each request to Anthropic names.
const ANTHROPIC_VERSION: &str = "2023-06-01";
const BEARER: &str = "Bearer ";

/// Fixed words: never the address, the key or the answer of the provider (MGW-005, LOG-007).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Fault {
    #[error("The provider refused the key.")]
    Key,
    #[error("The provider cannot be reached. Check the address: it must be public and use https.")]
    Unreachable,
    #[error("The provider did not answer as expected. Try again later.")]
    Unavailable,
    #[error("This provider gives no list of models. Type the names of the models.")]
    NoList,
}

#[derive(Deserialize)]
struct List {
    data: Vec<Model>,
}

#[derive(Deserialize)]
struct Model {
    id: String,
}

fn call(upstream: &Upstream, key: &str) -> Option<Call> {
    let call = Call::new(Method::Get, upstream.models()?.into());
    Some(match upstream.models_key_header() {
        KeyHeader::Bearer => {
            // Room for the whole value, so that no reallocation leaves a copy of the key.
            let mut bearer = String::with_capacity(BEARER.len() + key.len());
            bearer.push_str(BEARER);
            bearer.push_str(key);
            call.header("authorization", bearer)
        }
        KeyHeader::XApiKey => call
            .header("x-api-key", key)
            .header("anthropic-version", ANTHROPIC_VERSION),
    })
}

/// The names of the models, in order and each one time.
///
/// # Errors
/// [`Fault`].
pub async fn models(
    caller: &dyn Caller,
    upstream: &Upstream,
    key: &Secret,
) -> Result<Vec<String>, Fault> {
    let key = std::str::from_utf8(key.expose()).map_err(|_| Fault::Key)?;
    let call = call(upstream, key).ok_or(Fault::NoList)?;
    let answer = (caller.send(call).await).map_err(|_| Fault::Unreachable)?;
    match answer.status {
        200 => names(&answer.body),
        401 => Err(Fault::Key),
        // A firewall in front of a provider also says 403, with a page and not with JSON.
        403 if serde_json::from_slice::<IgnoredAny>(&answer.body).is_ok() => Err(Fault::Key),
        404 | 405 | 501 => Err(Fault::NoList),
        _ => Err(Fault::Unavailable),
    }
}

fn names(body: &[u8]) -> Result<Vec<String>, Fault> {
    let list: List = serde_json::from_slice(body).map_err(|_| Fault::NoList)?;
    let mut names: Vec<String> = (list.data.into_iter().map(|model| model.id))
        .filter(|name| is_model(name))
        .collect();
    names.sort();
    names.dedup();
    Ok(names)
}

#[cfg(test)]
mod tests;
