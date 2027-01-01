//! What a program that speaks ACP needs at its start to hold its mode: a version in which the mode
//! was measured, and the variables of the mode (TH262).

use std::path::{Path, PathBuf};

use agent_threads::control::Refusal;
use agent_threads::drive::acp::Place;
use agent_threads::drive::{Mode, Program};

/// The names of the instruction file of a folder, the first that is there.
const INSTRUCTIONS: [&str; 2] = ["AGENTS.md", "CLAUDE.md"];

/// # Errors
/// [`Refusal::CannotStart`] when `program` was not measured in `mode` at `version`.
pub(super) fn measured(program: Program, mode: Mode, version: Option<&str>) -> Result<(), Refusal> {
    program
        .acp()
        .and_then(|agent| agent.not_measured(mode, version))
        .map_or(Ok(()), |said| Err(Refusal::CannotStart { said }))
}

/// `env` with the variables that Anima sets for a start of `program` in `mode`, in place of those
/// of the person. `folder` is `None` for a start that has no work.
pub(in crate::threads::runner) fn with_variables(
    (program, mode): (Program, Mode),
    folder: Option<&Path>,
    mut env: Vec<(String, String)>,
) -> Vec<(String, String)> {
    let Some(agent) = program.acp() else {
        return env;
    };
    let files = match folder {
        Some(folder) if mode != Mode::FullAccess => instruction_files(folder),
        _ => Vec::new(),
    };
    let place = Place {
        folder: folder.unwrap_or(Path::new("/")),
        instructions: &files,
    };
    for (name, value) in (agent.sets)(mode, &place) {
        env.retain(|(named, _)| named != name);
        env.push((name.to_owned(), value));
    }
    env
}

/// The instruction files of the repository of `folder`, from its root down to the folder; only
/// those of the folder when it is in no repository. A link out of the repository is left out: the
/// repository could name a private file of the person with it.
fn instruction_files(folder: &Path) -> Vec<PathBuf> {
    let above = folder
        .ancestors()
        .position(|above| above.join(".git").exists())
        .unwrap_or(0);
    let Some(root) = folder
        .ancestors()
        .nth(above)
        .and_then(|root| root.canonicalize().ok())
    else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = folder
        .ancestors()
        .take(above + 1)
        .filter_map(|folder| {
            INSTRUCTIONS
                .iter()
                .filter_map(|name| folder.join(name).canonicalize().ok())
                .find(|file| file.is_file() && file.starts_with(&root))
        })
        .collect();
    files.reverse();
    files
}

#[cfg(test)]
mod tests;
