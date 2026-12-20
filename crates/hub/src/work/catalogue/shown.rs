//! The generated values that a person types, shown one time in the answer to the install
//! (OD-HOST-127, task H288). The root of the install gives them only to a person who signed in
//! with a login, a browser or a command-line token, never to an API key, a builder token or an
//! AI agent, whose install the queue refuses (`work::containers`). Showing a value adds
//! no copy and no place that keeps it: it stays only where the install puts it already, the
//! sealed environment file of the apply (`jobs.application_files`, kept until its job is
//! deleted), and no log line, event, audit entry or job record names it (LOG-007).

use async_graphql::Object;
use zeroize::Zeroizing;

/// One generated value that the entry names, with its label (K1 `CatalogueShownValue`). It has
/// no `Debug` and no `Clone`, so it reaches no log and leaves no stray copy.
pub struct Shown {
    variable: String,
    label: String,
    value: Zeroizing<String>,
}

impl Shown {
    pub(super) fn new(variable: &str, label: &str, value: &str) -> Self {
        Self {
            variable: variable.to_owned(),
            label: label.to_owned(),
            value: Zeroizing::new(value.to_owned()),
        }
    }
}

#[Object(name = "CatalogueShownValue")]
impl Shown {
    /// The name of the variable in the environment file.
    async fn variable(&self) -> &str {
        &self.variable
    }

    /// What the value is for, in the words of the entry.
    async fn label(&self) -> &str {
        &self.label
    }

    /// The value. The hub shows it this one time.
    async fn value(&self) -> &str {
        &self.value
    }
}
