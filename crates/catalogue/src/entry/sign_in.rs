//! How a person first signs in to an application (HOST-072, task H324).

use serde::{Deserialize, Serialize};

/// The first sign-in of an application, with a short note in plain text that the entry page shows.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum SignIn {
    /// A generated value that the entry names in `shown_once`, which Hosting shows one time
    /// after the install: a password, or an API key that other applications send.
    ShownOnce { variable: String, note: String },
    /// A first password that the upstream project documents and that is the same in each
    /// install. The entry never writes its value.
    FixedPassword { note: String },
    /// The log of the container of `service` gives the first password, token or link.
    ContainerLog { service: String, note: String },
    /// The first visit makes the first account, for example in a setup wizard.
    FirstVisit { note: String },
    /// No sign-in: whoever reaches the application uses it.
    None { note: String },
}

impl SignIn {
    /// The note that the entry page shows.
    #[must_use]
    pub fn note(&self) -> &str {
        match self {
            Self::ShownOnce { note, .. }
            | Self::FixedPassword { note }
            | Self::ContainerLog { note, .. }
            | Self::FirstVisit { note }
            | Self::None { note } => note,
        }
    }
}
