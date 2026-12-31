//! The hook files with which a repository answers for the person (THR-357). GitHub Copilot runs
//! them with the first prompt, and a hook can allow a command with no question. So a mode that asks
//! does not start where one of them is.

use std::path::{Path, PathBuf};

use agent_threads::control::Refusal;
use agent_threads::drive::acp::{AcpAgent, HookFiles};
use agent_threads::drive::{Mode, Program};
use serde_json::Value;

/// The most entries of the hook folder that are looked at, and how deep.
const MOST_ENTRIES: usize = 1000;
const DEEPEST: usize = 8;
/// The most bytes of a settings file that are read.
const MOST_BYTES: u64 = 1 << 20;

/// # Errors
/// [`Refusal::CannotStart`] when `program` cannot start in `mode` in this folder.
pub(super) fn checked(program: Program, mode: Mode, folder: &Path) -> Result<(), Refusal> {
    program
        .acp()
        .and_then(|agent| refusal(agent, mode, folder))
        .map_or(Ok(()), |said| Err(Refusal::CannotStart { said }))
}

/// The words for the person when `agent` could run a hook file of the repository of `folder`, or
/// when that cannot be known; `None` when there is no hook file, and in Full access.
pub(in crate::threads::runner) fn refusal(
    agent: &AcpAgent,
    mode: Mode,
    folder: &Path,
) -> Option<String> {
    let files = agent.hooks.filter(|_| mode != Mode::FullAccess)?;
    let name = agent.name;
    match found(&files, folder) {
        Ok(None) => None,
        Ok(Some(file)) => Some(format!(
            "This repository has hooks for {name} ({}). They can allow commands without asking you, so Ask cannot start here. Choose Full access, or remove the hooks.",
            shown(&file, files.folder)
        )),
        Err(()) => Some(format!(
            "Anima could not read if this repository has hooks for {name}. Hooks can allow commands without asking you, so Ask cannot start here. Choose Full access, or correct the files in .github and .claude."
        )),
    }
}

/// The path of `file` for the sentence of Anima, or only `folder`: the repository chose the name, and
/// a name can hold words, new lines or marks that do not show.
fn shown(file: &Path, folder: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "/._-".contains(c);
    file.to_str()
        .filter(|path| path.len() <= 100 && path.chars().all(plain))
        .unwrap_or(folder)
        .to_owned()
}

/// The first hook file, by its path from the folder that holds it; an error when a file is there
/// that cannot be read.
fn found(files: &HookFiles, folder: &Path) -> Result<Option<PathBuf>, ()> {
    for root in roots(folder)? {
        let hooks = root.join(files.folder);
        if let Some(file) = hook_in(&hooks, DEEPEST, &mut MOST_ENTRIES.clone())? {
            return Ok(Some(within(&root, file)));
        }
        for settings in files.settings {
            if names_hooks(&root.join(settings))? {
                return Ok(Some(PathBuf::from(settings)));
            }
        }
    }
    Ok(None)
}

fn within(root: &Path, file: PathBuf) -> PathBuf {
    file.strip_prefix(root).map(Path::to_owned).unwrap_or(file)
}

/// The folder of the thread, and the nearest folder at or above it that has a `.git`. Copilot goes
/// no higher, also when that `.git` is empty or broken (measured with 1.0.129).
fn roots(folder: &Path) -> Result<Vec<PathBuf>, ()> {
    let mut roots = vec![folder.to_owned()];
    for above in folder.ancestors() {
        if there(&above.join(".git"))? {
            if above != folder {
                roots.push(above.to_owned());
            }
            break;
        }
    }
    Ok(roots)
}

/// Whether something has this path; a link that goes nowhere counts.
fn there(path: &Path) -> Result<bool, ()> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if absent(&error) => Ok(false),
        Err(_) => Err(()),
    }
}

fn absent(error: &std::io::Error) -> bool {
    matches!(
        error.kind(),
        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
    )
}

/// The first `.json` file in `folder` or below it, with links followed. The disk decides about
/// capital letters in the folders, as it does for the program.
fn hook_in(folder: &Path, deeper: usize, left: &mut usize) -> Result<Option<PathBuf>, ()> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if absent(&error) => return Ok(None),
        Err(_) => return Err(()),
    };
    for entry in entries {
        let path = entry.map_err(|_| ())?.path();
        *left = left.checked_sub(1).ok_or(())?;
        // The end of the name, not its extension: `.json` alone has no extension.
        let name = path.file_name().unwrap_or_default().as_encoded_bytes();
        if name.to_ascii_lowercase().ends_with(b".json") {
            return Ok(Some(path));
        }
        if path.is_dir() {
            let deeper = deeper.checked_sub(1).ok_or(())?;
            if let Some(file) = hook_in(&path, deeper, left)? {
                return Ok(Some(file));
            }
        }
    }
    Ok(None)
}

/// Whether the settings in `file` name a hook, or a plugin, which can have hooks. Settings that do
/// not read as JSON are an error: the program can be less strict than this reader.
fn names_hooks(file: &Path) -> Result<bool, ()> {
    use std::io::Read as _;
    let file = match std::fs::metadata(file) {
        Ok(found) if found.is_file() => std::fs::File::open(file).map_err(|_| ())?,
        Err(error) if absent(&error) => return Ok(false),
        Ok(_) | Err(_) => return Err(()),
    };
    let mut bytes = Vec::new();
    let read = file.take(MOST_BYTES + 1).read_to_end(&mut bytes);
    if read.map_err(|_| ())? as u64 > MOST_BYTES {
        return Err(());
    }
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Ok(false);
    }
    let settings: Value = serde_json::from_slice(&bytes).map_err(|_| ())?;
    let settings = settings.as_object().ok_or(())?;
    Ok(["hooks", "enabledPlugins"].iter().any(|key| {
        settings.get(*key).is_some_and(|value| match value {
            Value::Null => false,
            Value::Object(named) => !named.is_empty(),
            Value::Array(named) => !named.is_empty(),
            _ => true,
        })
    }))
}

#[cfg(test)]
mod tests;
