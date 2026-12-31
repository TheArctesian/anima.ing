//! One request to the folder broker.
use crate::record::{Right, Who, notes::Why};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The most bytes of one request, with its line end. Two of the longest paths fit, also when JSON
/// writes each byte as six.
pub const MAX_REQUEST: u64 = 64 << 10;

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
    /// With the same `request_id` again, the answer is the folder that the first one made.
    Create {
        name: String,
        limit_bytes: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<Uuid>,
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
    /// `request_id` is as in `Create`.
    RestorePoint {
        id: Uuid,
        point: Uuid,
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        request_id: Option<Uuid>,
    },
    /// The daily work of one folder, so that no other change waits for all folders.
    Daily {
        id: Uuid,
    },
    /// One step towards enough free space: at most one daily point goes.
    MakeRoom {},
    /// Why the daily work of a folder was not done, for the person who asks later.
    NoteMissed {
        id: Uuid,
        code: Why,
    },
    /// Each path is relative to the folder. An empty one is its top.
    ListFiles {
        id: Uuid,
        path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        after: Option<String>,
    },
    MakeDirectory {
        id: Uuid,
        path: String,
    },
    MoveFile {
        id: Uuid,
        from: String,
        to: String,
    },
    /// `kind` is what the person saw at the path.
    RemoveFile {
        id: Uuid,
        path: String,
        kind: Kind,
        confirm: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Folder,
    File,
    /// Also a link, whatever it points to.
    Other,
}

impl Request {
    #[must_use]
    pub fn only_reads(&self) -> bool {
        matches!(
            self,
            Self::List {}
                | Self::Show { .. }
                | Self::Check {}
                | Self::ListPoints { .. }
                | Self::ListFiles { .. }
        )
    }

    /// It changes no folder, so it can come during maintenance, which can be what it tells about.
    #[must_use]
    pub fn only_notes(&self) -> bool {
        matches!(self, Self::NoteMissed { .. })
    }
}
