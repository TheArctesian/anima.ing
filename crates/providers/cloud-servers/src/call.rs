//! One request to a provider and its answer. The hub sends it; a test answers it.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use zeroize::Zeroizing;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

/// No `Debug`: a header or the body can hold a credential (LOG-007).
pub struct Call {
    pub method: Method,
    /// An absolute `https` address. It never holds a credential.
    pub url: String,
    pub headers: Vec<(&'static str, Zeroizing<String>)>,
    pub body: Option<Zeroizing<Vec<u8>>>,
    /// The SHA-256 of the one certificate that is accepted, for a server with its own
    /// certificate (Proxmox). `None` asks for a certificate of a public authority.
    pub pinned: Option<[u8; 32]>,
    /// The address is one that the person typed, which can be on their own network. Any other
    /// call goes to a public address only.
    pub own_address: bool,
}

impl Call {
    #[must_use]
    pub const fn new(method: Method, url: String) -> Self {
        Self {
            method,
            url,
            headers: Vec::new(),
            body: None,
            pinned: None,
            own_address: false,
        }
    }

    #[must_use]
    pub fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, Zeroizing::new(value.into())));
        self
    }

    #[must_use]
    pub fn body(mut self, content_type: &'static str, bytes: Vec<u8>) -> Self {
        self.body = Some(Zeroizing::new(bytes));
        self.header("content-type", content_type)
    }
}

/// An answer of any status. The body is what the provider wrote: hostile text until it is read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub body: Vec<u8>,
}

/// No answer came. The request can have arrived all the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the provider did not answer")]
pub struct Unreachable;

/// Sends the calls. It follows no redirect and tries no call twice.
#[async_trait]
pub trait Caller: Send + Sync {
    async fn send(&self, call: Call) -> Result<Answer, Unreachable>;

    /// The time for a signature.
    fn now(&self) -> DateTime<Utc>;
}
