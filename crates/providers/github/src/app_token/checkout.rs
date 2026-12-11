//! GitHub's installation token request for one repository checkout.
use std::num::NonZeroU64;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// One repository, and the access to its contents: `read` for a checkout, `write` for the run of a
/// bot of Code, which pushes its branch (OD-THR158: `contents: write` and `metadata: read` only).
#[derive(Clone, Copy)]
pub struct CheckoutScope {
    repository: NonZeroU64,
    contents: &'static str,
}

impl CheckoutScope {
    pub const REVOCATION_PATH: &str = "/installation/token";

    /// Read access to the contents of one repository.
    #[must_use]
    pub const fn new(repository_id: NonZeroU64) -> Self {
        Self {
            repository: repository_id,
            contents: "read",
        }
    }

    /// Write access to the contents of one repository, and read access to its metadata.
    #[must_use]
    pub const fn writing(repository_id: NonZeroU64) -> Self {
        Self {
            repository: repository_id,
            contents: "write",
        }
    }

    #[must_use]
    pub fn request(self) -> impl Serialize {
        let metadata = (self.contents == "write").then_some("read");
        Request {
            repository_ids: [self.repository],
            permissions: RequestedPermissions {
                contents: self.contents,
                metadata,
            },
        }
    }

    /// The transport may revoke a returned token even if GitHub gave it the wrong scope.
    /// A borrowed token stays in the transport's zeroized response body.
    #[must_use]
    pub fn read(self, body: &[u8]) -> Option<CheckoutTokenReply<'_>> {
        let token = serde_json::from_slice::<Token<'_>>(body).ok()?.token;
        if token.is_empty()
            || token.len() > 16 * 1024
            || !token.bytes().all(|b| b.is_ascii_graphic())
        {
            return None;
        }
        let scope = serde_json::from_slice::<Scope<'_>>(body).ok();
        let expires_at = scope
            .filter(|reply| {
                reply.repository_selection == "selected"
                    && reply.repositories[0].id == self.repository
                    && reply.permissions.contents == self.contents
                    && reply
                        .permissions
                        .metadata
                        .is_none_or(|level| level == "read")
            })
            .map(|reply| reply.expires_at);
        Some(CheckoutTokenReply { token, expires_at })
    }
}

pub struct CheckoutTokenReply<'a> {
    pub token: &'a str,
    /// Present only if GitHub confirmed precisely the requested authorization.
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
struct Request {
    repository_ids: [NonZeroU64; 1],
    permissions: RequestedPermissions,
}

#[derive(Serialize)]
struct RequestedPermissions {
    contents: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    metadata: Option<&'static str>,
}

#[derive(Deserialize)]
struct Token<'a> {
    token: &'a str,
}

#[derive(Deserialize)]
struct Scope<'a> {
    repository_selection: &'a str,
    repositories: [Repository; 1],
    #[serde(borrow)]
    permissions: Permissions<'a>,
    expires_at: DateTime<Utc>,
}

#[derive(Deserialize)]
struct Repository {
    id: NonZeroU64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Permissions<'a> {
    contents: &'a str,
    metadata: Option<&'a str>,
}
