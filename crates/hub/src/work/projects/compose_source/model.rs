//! An application source as the hub stores it.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::Enum;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::ids::{DeviceId, RepositoryId};

/// What the hub does when the followed branch moves (R-NEW-h23source).
#[derive(Enum, Clone, Copy, Debug, PartialEq, Eq)]
#[graphql(name = "ApplicationFollow")]
pub enum Follow {
    /// The application stays at its commit.
    Pinned,
    /// A newer commit waits as `pending` until the operator applies it.
    Review,
    /// A newer commit that passes each check is applied by itself.
    Auto,
}

impl Follow {
    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::Pinned => "pinned",
            Self::Review => "review",
            Self::Auto => "auto",
        }
    }

    pub(super) fn from_stored(text: &str) -> Self {
        match text {
            "review" => Self::Review,
            "auto" => Self::Auto,
            _ => Self::Pinned,
        }
    }
}

/// Why a newer commit waits even under AUTO: a fixed code, never text of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// The file at the newer commit breaks a Compose rule.
    RulesRefused,
    /// The file at the newer commit refers to a variable the applied one did not.
    NewVariable,
    /// The newer commit does not descend from the applied one (a force-push).
    HistoryRewritten,
}

impl Held {
    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::RulesRefused => "rules_refused",
            Self::NewVariable => "new_variable",
            Self::HistoryRewritten => "history_rewritten",
        }
    }

    pub(super) fn from_stored(text: &str) -> Option<Self> {
        [
            Self::RulesRefused,
            Self::NewVariable,
            Self::HistoryRewritten,
        ]
        .into_iter()
        .find(|held| held.as_str() == text)
    }

    /// The K1 code of `ApplicationSource.held`.
    pub(super) const fn code(self) -> &'static str {
        match self {
            Self::RulesRefused => "RULES_REFUSED",
            Self::NewVariable => "NEW_VARIABLE",
            Self::HistoryRewritten => "HISTORY_REWRITTEN",
        }
    }
}

/// One row of `projects.application_sources`.
#[derive(Clone, Debug)]
pub(super) struct Source {
    pub application: Uuid,
    pub device: DeviceId,
    pub repository: RepositoryId,
    pub path: String,
    pub branch: Option<String>,
    pub follow: Follow,
    pub commit: String,
    pub variables: Vec<String>,
    pub pending: Option<String>,
    pub held: Option<Held>,
    pub checked_at: Option<DateTime<Utc>>,
    pub problem: Option<String>,
    /// The operator's environment file, sealed by the vault.
    pub environment: Option<Vec<u8>>,
    pub pull: bool,
    pub keep: bool,
    /// When the operator or an apply last changed the source; a check does not change it.
    pub updated_at: DateTime<Utc>,
}

/// What the hub found at the newest check of a followed branch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Checked {
    pub pending: Option<String>,
    pub held: Option<Held>,
    /// Fixed words; never a provider reply or a path (LOG-007).
    pub problem: Option<&'static str>,
}
