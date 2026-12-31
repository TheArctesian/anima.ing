//! Why the hub did not do what was asked of a cloud account.

use async_graphql::Error as GraphQlError;

use super::providers::{FieldFault, ProviderError};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid},
    fleet::{credentials, devices, events},
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("database error")]
    Database(#[from] sqlx::Error),
    #[error("the credentials of the account cannot be stored or opened")]
    Credential(#[from] credentials::Error),
    #[error("the stored credentials of the account are not readable")]
    Stored(#[from] serde_json::Error),
    #[error("the audit entry cannot be written")]
    Trail(#[from] events::Error),
    #[error("the device cannot be read")]
    Device(#[from] devices::Error),
    #[error("the first boot cannot be packed")]
    Packing(#[from] std::io::Error),
    #[error(transparent)]
    Provider(#[from] ProviderError),
    #[error("{0}")]
    Field(#[from] FieldFault),
    /// `field` is the input field of K1.
    #[error("{message}")]
    Input {
        field: &'static str,
        message: &'static str,
    },
    #[error("{0}")]
    Conflict(&'static str),
    /// A limit that a person set on the account (CVM-031).
    #[error("{0}")]
    Limit(String),
    #[error("{0}")]
    NotFound(&'static str),
    #[error("{0}")]
    Unavailable(&'static str),
    /// The link of the hub refused; it has its own words for a person.
    #[error("{}", .0.message)]
    Link(GraphQlError),
}

impl Error {
    /// Whether the fault is the hub's own, so that a person cannot act on its words.
    const fn is_internal(&self) -> bool {
        matches!(
            self,
            Self::Database(_)
                | Self::Credential(_)
                | Self::Stored(_)
                | Self::Trail(_)
                | Self::Device(_)
                | Self::Packing(_)
        )
    }

    /// The words for a person, also stored with the account or the server.
    pub(super) fn words(&self) -> String {
        if self.is_internal() {
            "The hub had a fault of its own. Its log has the cause.".to_owned()
        } else {
            self.to_string()
        }
    }

    /// Whether the same work can succeed at a later try.
    pub(super) fn passes(&self) -> bool {
        match self {
            Self::Provider(error) => error.passes(),
            Self::Database(_) | Self::Device(_) | Self::Link(_) | Self::Unavailable(_) => true,
            _ => false,
        }
    }

    pub(crate) const fn no_server() -> Self {
        Self::NotFound("Anima has no cloud server with that ID.")
    }

    pub(crate) fn into_graphql(self) -> GraphQlError {
        match self {
            Self::Link(error) => error,
            Self::Provider(ProviderError::Unavailable | ProviderError::Limited) => {
                coded(self.words(), ErrorCode::Unavailable)
            }
            Self::Provider(ProviderError::Busy) | Self::Conflict(_) | Self::Limit(_) => {
                coded(self.words(), ErrorCode::Conflict)
            }
            Self::Provider(ProviderError::NotFound) | Self::NotFound(_) => {
                coded(self.words(), ErrorCode::NotFound)
            }
            Self::Provider(_) => coded(self.words(), ErrorCode::Validation),
            Self::Unavailable(_) => coded(self.words(), ErrorCode::Unavailable),
            Self::Field(fault) => invalid(&[FieldError::new(fault.key, fault.rule)]),
            Self::Input { field, message } => invalid(&[FieldError::new(field, message)]),
            other => internal(other),
        }
    }
}
