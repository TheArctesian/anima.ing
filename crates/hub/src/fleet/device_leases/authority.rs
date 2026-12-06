use serde::{Deserialize, Serialize};

use super::Error;
use crate::fleet::access::{Scope, TokenKind};
use crate::ids::{OperatorId, TokenId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HolderKind {
    Login,
    Browser,
    ApiKey,
}

/// Audit identity for a hub token. The token's credential value is absent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holder {
    pub account: OperatorId,
    pub token: TokenId,
    pub kind: HolderKind,
    pub name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caller(Holder);

impl Caller {
    /// The lease permission is supplied by the authenticated token lookup, never by a request.
    ///
    /// # Errors
    /// Returns `Forbidden` unless the authenticated token has device lease authority.
    pub fn authenticated(holder: Holder, scope: Scope, device_lease: bool) -> Result<Self, Error> {
        match (holder.kind, scope, device_lease) {
            (HolderKind::Login | HolderKind::Browser, Scope::Write, _)
            | (HolderKind::ApiKey, Scope::Write, true) => Ok(Self(holder)),
            _ => Err(Error::Forbidden),
        }
    }

    /// # Errors
    /// Returns `Forbidden` for a token kind that cannot hold a lease.
    pub fn kind(kind: TokenKind) -> Result<HolderKind, Error> {
        match kind {
            TokenKind::Login => Ok(HolderKind::Login),
            TokenKind::Browser => Ok(HolderKind::Browser),
            TokenKind::ApiKey => Ok(HolderKind::ApiKey),
            TokenKind::Builder | TokenKind::CommandLine => Err(Error::Forbidden),
        }
    }

    #[must_use]
    pub const fn holder(&self) -> &Holder {
        &self.0
    }

    #[must_use]
    pub const fn is_operator(&self) -> bool {
        matches!(self.0.kind, HolderKind::Login | HolderKind::Browser)
    }

    pub(super) fn sees(&self, holder: &Holder, account_view: bool) -> bool {
        self.0.account == holder.account
            && (self.0.token == holder.token || (account_view && self.is_operator()))
    }
}
