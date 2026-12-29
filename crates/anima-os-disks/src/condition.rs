//! What a person is told about the state of a drive. `Unknown` never turns into `Good`.
use serde::{Deserialize, Serialize};

/// From the least to the most serious, so that the greater of two is the one to show.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Health {
    Good,
    Unknown,
    Watch,
    Replace,
    Missing,
}

/// A state with the stable code of its reason. Only `Good` has no reason.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Condition {
    pub health: Health,
    pub reason: Option<String>,
}

impl Condition {
    #[must_use]
    pub fn good() -> Self {
        Self {
            health: Health::Good,
            reason: None,
        }
    }

    #[must_use]
    pub fn new(health: Health, reason: &str) -> Self {
        Self {
            health,
            reason: Some(reason.to_owned()),
        }
    }

    #[must_use]
    pub fn unknown(reason: &str) -> Self {
        Self::new(Health::Unknown, reason)
    }

    /// The more serious of the two; this one when they are equal.
    #[must_use]
    pub fn or_worse(self, other: Self) -> Self {
        if other.health > self.health {
            other
        } else {
            self
        }
    }
}
