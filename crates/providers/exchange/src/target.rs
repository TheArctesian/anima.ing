//! Where a request goes: below `api_base`, to its GraphQL endpoint, or to an asset on a declared
//! host (K-E1 Section 1a, R-NEW-socialpreview).

use std::fmt;

use serde_json::Value;

use crate::exchange::RequestError;

/// The longest asset address the hub reads.
const MAX_ASSET_ADDRESS: usize = 2048;

/// The three targets of a request. `Debug` never shows the address of an asset: it can hold a
/// token of a private repository (LOG-007).
#[derive(Clone, PartialEq, Eq)]
pub enum Target {
    /// A `GET` of the request's path below `api_base`.
    Path,
    /// `POST {api_base}/graphql` of a document that the declaration lists.
    Query {
        document: &'static str,
        variables: Value,
    },
    /// A `GET` of an image, with no `Authorization` header.
    Asset { url: String },
}

impl fmt::Debug for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path => f.write_str("Path"),
            Self::Query { document, .. } => f
                .debug_struct("Query")
                .field("document", document)
                .finish_non_exhaustive(),
            Self::Asset { .. } => f.debug_struct("Asset").finish_non_exhaustive(),
        }
    }
}

/// The host of `url`, in lower case, when `url` is `https`, holds no user or password and names
/// one of `hosts`; parsed by hand, so it never trusts what a URL parser would repair.
///
/// # Errors
/// [`RequestError`] for each other address.
pub(crate) fn asset_host<'a>(url: &str, hosts: &[&'a str]) -> Result<&'a str, RequestError> {
    let plain =
        url.len() <= MAX_ASSET_ADDRESS && url.chars().all(|c| c.is_ascii_graphic() && c != '\\');
    if !plain {
        return Err(RequestError::Unreadable);
    }
    let (scheme, rest) = url.split_once("://").ok_or(RequestError::NotHttps)?;
    if !scheme.eq_ignore_ascii_case("https") {
        return Err(RequestError::NotHttps);
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.contains('@') {
        return Err(RequestError::HoldsCredentials);
    }
    hosts
        .iter()
        .copied()
        .find(|host| host.eq_ignore_ascii_case(authority))
        .ok_or(RequestError::HostNotDeclared)
}
