//! Why the hub did not do what was asked of a DNS account.

use async_graphql::Error as GraphQlError;

use super::provider::Fault;
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid},
    fleet::{credentials, events},
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("database error")]
    Database(#[from] sqlx::Error),
    #[error("the token of the account cannot be stored or opened")]
    Credential(#[from] credentials::Error),
    #[error("the stored token of the account is not text")]
    Stored(#[from] std::str::Utf8Error),
    #[error("the audit entry cannot be written")]
    Trail(#[from] events::Error),
    #[error("the write of the change stopped")]
    Stopped(#[from] tokio::task::JoinError),
    #[error(transparent)]
    Provider(#[from] Fault),
    /// `field` is the input field of K1.
    #[error("{message}")]
    Input {
        field: &'static str,
        message: &'static str,
    },
    #[error("{0}")]
    Conflict(&'static str),
    #[error("Programs asked the DNS provider too often. Try again in a minute.")]
    Paced,
    #[error("{0}")]
    NotFound(&'static str),
}

impl Error {
    pub(super) fn into_graphql(self) -> GraphQlError {
        let code = match &self {
            Self::Provider(Fault::Unavailable | Fault::Limited) | Self::Paced => {
                ErrorCode::Unavailable
            }
            Self::Provider(Fault::NotFound) | Self::NotFound(_) => ErrorCode::NotFound,
            Self::Provider(_) => ErrorCode::Validation,
            Self::Conflict(_) => ErrorCode::Conflict,
            Self::Input { field, message } => {
                return invalid(&[FieldError::new(field, *message)]);
            }
            _ => return internal(self),
        };
        coded(self.to_string(), code)
    }
}
