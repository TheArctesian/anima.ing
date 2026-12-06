//! Person-side native worktree terminal frames. Bytes are never written to the runner record.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub mod scripts;

pub const MAX_INPUT: usize = 4_096;
pub const MAX_READ: usize = 16_384;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Open {
        thread: Uuid,
        rows: u16,
        cols: u16,
    },
    Read {
        thread: Uuid,
        after: u64,
    },
    Write {
        thread: Uuid,
        bytes: Vec<u8>,
    },
    Resize {
        thread: Uuid,
        rows: u16,
        cols: u16,
    },
    Close {
        thread: Uuid,
    },
    ListSessions {
        thread: Uuid,
    },
    ListSessionHistory {
        thread: Uuid,
    },
    Session {
        thread: Uuid,
        session: Uuid,
        command: SessionAction,
    },
    Repository {
        thread: Uuid,
        repository: String,
        terminal: RepositoryAction,
    },
    ProjectScripts {
        thread: Uuid,
        worktree: std::path::PathBuf,
        action: scripts::ScriptAction,
    },
}

/// A separate frame keeps older runners from applying a request to the default terminal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SessionAction {
    Open { rows: u16, cols: u16 },
    Attach { rows: u16, cols: u16 },
    Read { after: u64 },
    Write { bytes: Vec<u8> },
    Resize { rows: u16, cols: u16 },
    Close,
}

/// Named sessions for one explicit registered repository (TH41, TH49).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum RepositoryAction {
    ListSessions,
    Session {
        session: Uuid,
        command: SessionAction,
    },
}

impl Action {
    #[must_use]
    pub const fn thread(&self) -> Uuid {
        match *self {
            Self::Open { thread, .. }
            | Self::Read { thread, .. }
            | Self::Write { thread, .. }
            | Self::Resize { thread, .. }
            | Self::Close { thread }
            | Self::ListSessions { thread }
            | Self::ListSessionHistory { thread }
            | Self::ProjectScripts { thread, .. }
            | Self::Session { thread, .. }
            | Self::Repository { thread, .. } => thread,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Outcome {
    Ready,
    Sessions {
        sessions: Vec<Uuid>,
    },
    SessionHistory {
        running: Vec<Uuid>,
        completed: Vec<Uuid>,
    },
    ProjectScripts {
        project: std::path::PathBuf,
        worktree: std::path::PathBuf,
        scripts: Vec<scripts::Script>,
    },
    ScriptPrepared {
        session: Uuid,
    },
    ScriptStatus {
        session: Uuid,
        status: scripts::ScriptRunStatus,
    },
    Chunk {
        bytes: Vec<u8>,
        next: u64,
        skipped: bool,
        ended: bool,
    },
    Refused {
        words: String,
    },
}
