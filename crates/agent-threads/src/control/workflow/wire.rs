use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{StepDraft, Workflow};
use crate::control::terminal::scripts::Script;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    List {
        thread: Uuid,
    },
    Create {
        id: Uuid,
        thread: Uuid,
        name: String,
        steps: Vec<StepDraft>,
    },
    Read {
        id: Uuid,
        thread: Uuid,
    },
    Prepare {
        id: Uuid,
        thread: Uuid,
        step: Uuid,
    },
    Run {
        id: Uuid,
        thread: Uuid,
        step: Uuid,
        session: Uuid,
    },
    SetPaused {
        id: Uuid,
        thread: Uuid,
        paused: bool,
        expected: u32,
    },
    Acknowledge {
        id: Uuid,
        thread: Uuid,
        step: Uuid,
        attempt: Uuid,
    },
}

impl Action {
    #[must_use]
    pub const fn thread(&self) -> Uuid {
        match *self {
            Self::List { thread }
            | Self::Create { thread, .. }
            | Self::Read { thread, .. }
            | Self::Prepare { thread, .. }
            | Self::Run { thread, .. }
            | Self::SetPaused { thread, .. }
            | Self::Acknowledge { thread, .. } => thread,
        }
    }

    #[must_use]
    pub const fn workflow(&self) -> Option<Uuid> {
        match *self {
            Self::List { .. } => None,
            Self::Create { id, .. }
            | Self::Read { id, .. }
            | Self::Prepare { id, .. }
            | Self::Run { id, .. }
            | Self::SetPaused { id, .. }
            | Self::Acknowledge { id, .. } => Some(id),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Outcome {
    Listed {
        workflows: Vec<Workflow>,
    },
    Saved {
        state: Workflow,
    },
    Prepared {
        step: Uuid,
        session: Uuid,
        script: Script,
    },
    Refused {
        words: String,
    },
}
