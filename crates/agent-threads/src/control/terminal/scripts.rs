use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{control::listing::checked_title, marks::is_hidden_mark};

pub const MOST_SCRIPTS: usize = 32;
const MAX_COMMAND: usize = 4_096;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptDraft {
    pub id: Uuid,
    pub name: String,
    pub command: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Script {
    #[serde(flatten)]
    pub draft: ScriptDraft,
    pub revision: Uuid,
}

/// The receipt of one script PTY. Only a natural exit carries a process code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ScriptRunStatus {
    #[default]
    Submitted,
    Exited {
        code: i32,
    },
    Closed,
    Revoked,
    Unconfirmed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ScriptAction {
    List,
    Save {
        draft: ScriptDraft,
        #[serde(default)]
        previous: Option<Uuid>,
    },
    Remove {
        id: Uuid,
        revision: Uuid,
    },
    Prepare {
        id: Uuid,
        revision: Uuid,
    },
    Status {
        session: Uuid,
    },
    Run {
        id: Uuid,
        revision: Uuid,
        session: Uuid,
        rows: u16,
        cols: u16,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ScriptProblem {
    #[error("Enter a name for the project script.")]
    Name,
    #[error("Enter a project script command with no hidden marks or controls.")]
    Command,
    #[error("This project script has an invalid ID.")]
    Id,
    #[error("The project script changed. Review its current command.")]
    Changed,
    #[error("This project already has {MOST_SCRIPTS} saved scripts.")]
    Full,
}

impl ScriptDraft {
    fn checked(mut self) -> Result<Self, ScriptProblem> {
        if self.id.is_nil() {
            return Err(ScriptProblem::Id);
        }
        self.name = checked_title(&self.name).map_err(|_| ScriptProblem::Name)?;
        if self.command.len() > MAX_COMMAND
            || self.command.trim().is_empty()
            || self
                .command
                .chars()
                .any(|c| (c.is_control() && !matches!(c, '\t' | '\n')) || is_hidden_mark(c))
        {
            return Err(ScriptProblem::Command);
        }
        Ok(self)
    }
}

/// Applies an operator edit only to the script revision shown in the editor.
///
/// # Errors
/// A bad draft, competing edit, or full catalog.
pub fn save(
    scripts: &mut Vec<Script>,
    draft: ScriptDraft,
    previous: Option<Uuid>,
    revision: Uuid,
) -> Result<bool, ScriptProblem> {
    let draft = draft.checked()?;
    if let Some(saved) = scripts.iter_mut().find(|saved| saved.draft.id == draft.id) {
        if saved.draft == draft {
            return Ok(false);
        }
        if Some(saved.revision) != previous {
            return Err(ScriptProblem::Changed);
        }
        *saved = Script { draft, revision };
        return Ok(true);
    }
    if previous.is_some() {
        return Err(ScriptProblem::Changed);
    }
    if scripts.len() >= MOST_SCRIPTS {
        return Err(ScriptProblem::Full);
    }
    scripts.push(Script { draft, revision });
    Ok(true)
}

/// Removes the exact script revision, allowing a previous removal to be retried.
///
/// # Errors
/// A competing edit changed the script.
pub fn remove(scripts: &mut Vec<Script>, id: Uuid, revision: Uuid) -> Result<bool, ScriptProblem> {
    let Some(at) = scripts.iter().position(|script| script.draft.id == id) else {
        return Ok(false);
    };
    if scripts[at].revision != revision {
        return Err(ScriptProblem::Changed);
    }
    scripts.remove(at);
    Ok(true)
}
