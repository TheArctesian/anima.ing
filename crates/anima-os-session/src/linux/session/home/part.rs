//! One part of the home: its value, or why there is none.
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum Part<T> {
    Known {
        at: u64,
        value: T,
    },
    /// The last good value, with the time of that value.
    Stale {
        at: u64,
        value: T,
    },
    Unavailable {
        reason: Reason,
    },
    /// This version does not have the part.
    Unsupported,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    /// The owner of the value answered, and it has no value yet.
    NotReported,
    Failed,
}

impl<T> Part<T> {
    pub fn known(&self) -> bool {
        matches!(self, Self::Known { .. })
    }

    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Known { value, .. } | Self::Stale { value, .. } => Some(value),
            Self::Unavailable { .. } | Self::Unsupported => None,
        }
    }
}

impl<T> Part<T> {
    pub fn map<U>(self, change: impl FnOnce(T) -> U) -> Part<U> {
        match self {
            Self::Known { at, value } => Part::Known {
                at,
                value: change(value),
            },
            Self::Stale { at, value } => Part::Stale {
                at,
                value: change(value),
            },
            Self::Unavailable { reason } => Part::Unavailable { reason },
            Self::Unsupported => Part::Unsupported,
        }
    }
}

impl<T: Clone> Part<T> {
    /// This part, or the last good value marked as old when this part could not be read.
    pub fn or_last(self, last: Option<&Self>) -> Self {
        match (&self, last) {
            (
                Self::Unavailable { .. },
                Some(Self::Known { at, value } | Self::Stale { at, value }),
            ) => Self::Stale {
                at: *at,
                value: value.clone(),
            },
            _ => self,
        }
    }
}
