//! The list of models that a provider gives for a key. It is also the check of the address at the
//! connection (MGW-020): [`Caller`] reaches public addresses only, connects to the address that it
//! checked and follows no redirect. Some providers give the list to anyone, so a list does not
//! always prove that the key works; [`check`] asks such a provider about the key, if it can.

use reqwest::Url;
use serde::{Deserialize, de::IgnoredAny};

use super::{
    connection::is_model,
    key,
    upstream::{KeyHeader, Upstream},
};
use crate::fleet::{
    cloud_servers::providers::{Call, Caller, Method},
    credentials::Secret,
};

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

fn call(upstream: &Upstream, address: Url, secret: &str) -> Call {
    let call = Call::new(Method::Get, address.into());
    let header = upstream.models_key_header();
    let call = key::signed(call, header, secret);
    match header {
        KeyHeader::Bearer => call,
        KeyHeader::XApiKey => call.header("anthropic-version", key::ANTHROPIC_VERSION),
    }
}

/// The answer to a read of `address`, when it is a 200.
async fn read(
    caller: &dyn Caller,
    upstream: &Upstream,
    (address, key): (Url, &Secret),
) -> Result<Vec<u8>, Fault> {
    let key = std::str::from_utf8(key.expose()).map_err(|_| Fault::Key)?;
    let call = call(upstream, address, key);
    let answer = (caller.send(call).await).map_err(|_| Fault::Unreachable)?;
    match answer.status {
        200 => Ok(answer.body),
        401 => Err(Fault::Key),
        // A firewall in front of a provider also says 403, with a page and not with JSON.
        403 if serde_json::from_slice::<IgnoredAny>(&answer.body).is_ok() => Err(Fault::Key),
        404 | 405 | 501 => Err(Fault::NoList),
        _ => Err(Fault::Unavailable),
    }
}

/// Asks the provider about the address and the key before the hub keeps them. A provider with no
/// list and no answer about keys passes.
///
/// # Errors
/// [`Fault`], and never `NoList`.
pub async fn check(caller: &dyn Caller, upstream: &Upstream, key: &Secret) -> Result<(), Fault> {
    let passed = |fault| match fault {
        Fault::NoList => Ok(()),
        fault => Err(fault),
    };
    if let Some(address) = upstream.key_check() {
        let known = read(caller, upstream, (address, key)).await;
        known.map(drop).or_else(passed)?;
    }
    models(caller, upstream, key)
        .await
        .map(drop)
        .or_else(passed)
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
    let address = upstream.models().ok_or(Fault::NoList)?;
    names(&read(caller, upstream, (address, key)).await?)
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
