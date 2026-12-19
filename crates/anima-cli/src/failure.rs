//! Why a command failed: the exit code (CMD-021) and the `--json` code and hint (CMD-022).

use crate::auth::token_store::StoreError;
use crate::contexts::config::ConfigError;
use crate::hub::{Code, FieldError, HubError};

/// A sentence is never printed as if it were a command (CMD-022).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hint {
    /// A command the operator can paste.
    Run(String),
    Say(String),
}

impl Hint {
    #[must_use]
    pub fn run(command: impl Into<String>) -> Self {
        Self::Run(command.into())
    }

    #[must_use]
    pub fn say(sentence: impl Into<String>) -> Self {
        Self::Say(sentence.into())
    }

    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::Run(text) | Self::Say(text) => text,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Failure {
    #[error(transparent)]
    Hub(#[from] HubError),
    #[error("{message}")]
    Usage { message: String, hint: Option<Hint> },
    #[error("{message}")]
    NotFound { message: String, hint: Option<Hint> },
    /// The hub or the device refused for a reason that has its own next step, not the token.
    #[error("{message}")]
    Forbidden { message: String, hint: Option<Hint> },
    #[error("{message}")]
    NotDelivered { message: String },
    #[error("Nothing was changed: you did not confirm.")]
    Declined,
    #[error("Nothing was changed: the question was cancelled.")]
    Cancelled,
    #[error("{message}")]
    Conflict { message: String },
    #[error("You are not signed in to {origin}.")]
    SignedOut { origin: String },
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("Could not read {what}: {reason}.")]
    Input { what: String, reason: String },
    #[error("Stopped paging: {reason}.")]
    Paging { reason: String },
    /// Standard output failed (not a closed pipe).
    #[error("Could not write the output: {reason}.")]
    Write { reason: String },
    /// A long-running command ended undone; `status` is the exit code a script reads.
    #[error("{message}")]
    Ended { message: String, status: u8 },
    /// A dependency that is not the hub, such as the Anima.ing account, gave no answer that the
    /// command can use.
    #[error("{message}")]
    Unavailable { message: String },
}

/// CMD-021.
pub mod exit {
    pub const FAILURE: u8 = 1;
    pub const USAGE: u8 = 2;
    pub const NOT_FOUND: u8 = 3;
    pub const SIGN_IN: u8 = 4;
    pub const NOT_PERMITTED: u8 = 5;
    pub const CONFLICT: u8 = 6;
    pub const UNAVAILABLE: u8 = 7;
}

impl Failure {
    /// A usage failure that names the flag that would have given the missing value (CMD-023).
    #[must_use]
    pub fn missing(what: &str, flag: &str) -> Self {
        Self::Usage {
            message: format!(
                "{what} is needed and --no-input is set (or no terminal): pass {flag}."
            ),
            hint: None,
        }
    }

    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Hub(error) => error.code().as_str(),
            Self::Store(StoreError::KeyStore(_)) | Self::Unavailable { .. } => {
                Code::Unavailable.as_str()
            }
            Self::Usage { .. } => "USAGE",
            Self::Declined | Self::Cancelled => "DECLINED",
            Self::Forbidden { .. } => Code::Forbidden.as_str(),
            Self::NotFound { .. } => Code::NotFound.as_str(),
            Self::Conflict { .. } => Code::Conflict.as_str(),
            Self::SignedOut { .. } => Code::Unauthenticated.as_str(),
            Self::Config(_)
            | Self::Store(_)
            | Self::Input { .. }
            | Self::Write { .. }
            | Self::Paging { .. }
            | Self::NotDelivered { .. } => "FAILED",
            Self::Ended { status, .. } => match *status {
                exit::UNAVAILABLE => Code::Unavailable.as_str(),
                exit::SIGN_IN => Code::Unauthenticated.as_str(),
                exit::NOT_FOUND => Code::NotFound.as_str(),
                _ => "FAILED",
            },
        }
    }

    #[must_use]
    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::Hub(error) => match error.code() {
                Code::Unauthenticated => exit::SIGN_IN,
                Code::Forbidden => exit::NOT_PERMITTED,
                Code::NotFound => exit::NOT_FOUND,
                Code::Validation => exit::USAGE,
                Code::Conflict => exit::CONFLICT,
                Code::Unavailable => exit::UNAVAILABLE,
                Code::Internal => exit::FAILURE,
            },
            Self::Usage { .. } => exit::USAGE,
            Self::Forbidden { .. } => exit::NOT_PERMITTED,
            Self::NotFound { .. } => exit::NOT_FOUND,
            Self::Conflict { .. } => exit::CONFLICT,
            Self::Ended { status, .. } => *status,
            Self::SignedOut { .. } => exit::SIGN_IN,
            Self::Store(StoreError::KeyStore(_)) | Self::Unavailable { .. } => exit::UNAVAILABLE,
            Self::Declined
            | Self::Cancelled
            | Self::Config(_)
            | Self::Store(_)
            | Self::Input { .. }
            | Self::Write { .. }
            | Self::Paging { .. }
            | Self::NotDelivered { .. } => exit::FAILURE,
        }
    }

    #[must_use]
    pub fn hint(&self) -> Option<Hint> {
        match self {
            Self::Usage { hint, .. }
            | Self::NotFound { hint, .. }
            | Self::Forbidden { hint, .. } => hint.clone(),
            Self::SignedOut { .. } => Some(Hint::run(SIGN_IN)),
            Self::Store(StoreError::KeyStore(_)) => Some(Hint::say(
                "Unlock the desktop key store and restart the agent from that desktop session. On a headless computer, run anima auth login there to use its private file store.",
            )),
            Self::Hub(error) => match error.code() {
                Code::Unauthenticated => Some(Hint::run(SIGN_IN)),
                Code::Forbidden => Some(Hint::say(
                    "An API key cannot do everything: check it with `anima auth status` or sign in with `anima auth login`.",
                )),
                Code::Unavailable => Some(Hint::run("anima auth status")),
                _ => None,
            },
            Self::Conflict { .. }
            | Self::Declined
            | Self::Cancelled
            | Self::NotDelivered { .. }
            | Self::Config(_)
            | Self::Store(_)
            | Self::Input { .. }
            | Self::Write { .. }
            | Self::Paging { .. }
            | Self::Ended { .. }
            | Self::Unavailable { .. } => None,
        }
    }

    #[must_use]
    pub fn fields(&self) -> &[FieldError] {
        match self {
            Self::Hub(error) => error.fields(),
            _ => &[],
        }
    }
}

const SIGN_IN: &str = "anima auth login";
