//! Person-side native worktree terminal frames. Bytes are never written to the runner record.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const MAX_INPUT: usize = 4_096;
pub const MAX_READ: usize = 16_384;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Open { thread: Uuid, rows: u16, cols: u16 },
    Read { thread: Uuid, after: u64 },
    Write { thread: Uuid, bytes: Vec<u8> },
    Resize { thread: Uuid, rows: u16, cols: u16 },
    Close { thread: Uuid },
}

impl Action {
    #[must_use]
    pub const fn thread(&self) -> Uuid {
        match *self {
            Self::Open { thread, .. }
            | Self::Read { thread, .. }
            | Self::Write { thread, .. }
            | Self::Resize { thread, .. }
            | Self::Close { thread } => thread,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Outcome {
    Ready,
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
