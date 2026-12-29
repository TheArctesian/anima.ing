//! One request to the folder broker.
use crate::record::{Right, Who};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "action",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Request {
    // Empty braces, because serde accepts unknown fields beside a plain name.
    List {},
    Show {
        id: Uuid,
    },
    Check {},
    Create {
        name: String,
        limit_bytes: u64,
    },
    Rename {
        id: Uuid,
        name: String,
    },
    SetLimit {
        id: Uuid,
        limit_bytes: u64,
    },
    /// No right takes the access away.
    SetAccess {
        id: Uuid,
        who: Who,
        right: Option<Right>,
    },
    Remove {
        id: Uuid,
        confirm: String,
    },
    Undelete {
        id: Uuid,
    },
    Purge {
        id: Uuid,
        confirm: String,
    },
    AddPoint {
        id: Uuid,
    },
    /// A point for one copy. The caller chooses the identifier and stores it first, so that a
    /// stop at any moment leaves no point that nobody removes.
    AddTemporaryPoint {
        id: Uuid,
        point: Uuid,
    },
    ListPoints {
        id: Uuid,
    },
    RemovePoint {
        id: Uuid,
        point: Uuid,
        confirm: String,
    },
    RestorePoint {
        id: Uuid,
        point: Uuid,
        name: String,
    },
    /// The daily work of one folder, so that no other change waits for all folders.
    Daily {
        id: Uuid,
    },
}

impl Request {
    #[must_use]
    pub fn only_reads(&self) -> bool {
        matches!(
            self,
            Self::List {} | Self::Show { .. } | Self::Check {} | Self::ListPoints { .. }
        )
    }
}
