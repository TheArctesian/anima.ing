//! One request, one reply and what the provider made of it (SRC-006).

use serde_json::Value;

use crate::target::{Target, asset_host};

/// The only method a provider can ask for: it cannot express a write (PRJ-017). A
/// [`Target::Query`] is sent as a `POST` of a read-only document that the declaration lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
}

/// A path or an address the engine would refuse to send. Fixed words: never the address.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum RequestError {
    #[error("the path must start with a single slash")]
    NotAbsolutePath,
    #[error("the path must not name a host or hold credentials")]
    NamesAHost,
    #[error("the path must not hold a dot segment or an encoded dot")]
    DotSegment,
    #[error("an asset address must be https")]
    NotHttps,
    #[error("an asset address must not hold a user or a password")]
    HoldsCredentials,
    #[error("the host of an asset address is not one that the source declares")]
    HostNotDeclared,
    #[error("an asset address must be printable ASCII of at most 2048 characters")]
    Unreadable,
}

/// What a provider wants fetched: below the source's `api_base`, or a [`Target`] of
/// K-E1 Section 1a. `path` and `query` are empty for an asset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub method: Method,
    pub path: String,
    pub query: Vec<(String, String)>,
    pub target: Target,
}

impl Request {
    /// A `GET` of `path` with `query`; the engine's URL is always `api_base` plus this path.
    ///
    /// # Errors
    /// [`RequestError`] when the path could point away from `api_base`.
    pub fn get(path: &str, query: &[(&str, &str)]) -> Result<Self, RequestError> {
        if !path.starts_with('/') || path.starts_with("//") {
            return Err(RequestError::NotAbsolutePath);
        }
        if path.contains("://") || path.contains('@') {
            return Err(RequestError::NamesAHost);
        }
        if has_dot_segment(path) {
            return Err(RequestError::DotSegment);
        }
        Ok(Self {
            method: Method::Get,
            path: path.to_owned(),
            query: query
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
                .collect(),
            target: Target::Path,
        })
    }

    /// `POST {api_base}/graphql` of `document`; the engine sends only a document that the
    /// declaration lists (PRJ-017).
    #[must_use]
    pub fn graphql(document: &'static str, variables: Value) -> Self {
        Self {
            method: Method::Get,
            path: "/graphql".to_owned(),
            query: Vec::new(),
            target: Target::Query {
                document,
                variables,
            },
        }
    }

    /// A `GET` of the image at `url`, on one of `hosts`, with no `Authorization` header.
    ///
    /// # Errors
    /// [`RequestError`] when `url` is not `https`, holds a user or a password, or names a host
    /// that is not in `hosts`.
    pub fn asset(url: &str, hosts: &[&str]) -> Result<Self, RequestError> {
        asset_host(url, hosts)?;
        Ok(Self {
            method: Method::Get,
            path: String::new(),
            query: Vec::new(),
            target: Target::Asset {
                url: url.to_owned(),
            },
        })
    }
}

/// Whether `path` has a `.` or `..` segment or an encoded dot, either of which a URL parser resolves.
fn has_dot_segment(path: &str) -> bool {
    path.split('/')
        .any(|segment| segment == "." || segment == "..")
        || path
            .as_bytes()
            .windows(3)
            .any(|w| w[0] == b'%' && w[1] == b'2' && w[2].eq_ignore_ascii_case(&b'e'))
}

/// What the engine got back. The provider only reads it.
#[derive(Clone, Copy, Debug)]
pub struct Response<'a> {
    pub status: u16,
    pub body: Body<'a>,
    pub link: Option<&'a str>,
}

/// The body of a reply, as far as the engine read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body<'a> {
    Read(&'a [u8]),
    /// The body was larger than the hub reads, and none of it was kept.
    TooLarge,
}

/// Something wrong the operator should read, in fixed words, never a provider reply (LOG-007).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub code: &'static str,
    pub subject: String,
    pub message: String,
}

/// What a provider made of one response: records, its new slice of state and problems.
#[derive(Clone, Debug, PartialEq)]
pub struct Normalised<R> {
    pub records: Vec<R>,
    pub state: Value,
    pub problems: Vec<Problem>,
}

/// The top-level key of a slice that the hub keeps in memory for the rest of the run and never
/// stores (K-E1 Section 1a). A provider puts there what must not rest in the database, such as an
/// address that holds a token, and finds the key gone at the start of the next run.
pub const VOLATILE: &str = "volatile";

/// The slice as the hub stores it: the same value without its [`VOLATILE`] key.
#[must_use]
pub fn stored_slice(slice: &Value) -> Value {
    let mut stored = slice.clone();
    if let Some(object) = stored.as_object_mut() {
        object.remove(VOLATILE);
    }
    stored
}
