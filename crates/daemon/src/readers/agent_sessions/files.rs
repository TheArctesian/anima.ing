//! Only session files under the session folders: never a link, and never a settings or credential
//! file of the programs (AIS-018, AIS-022, K8 Section 4).

use std::fs::{self, DirEntry, File};
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use daemon_core::agent_usage::{Source, grok_working_folder};

use super::session_folders::SessionFolder;

/// The most files one walk lists, so a folder full of files cannot hold the daemon.
const MAX_FILES: usize = 100_000;

const SUB_AGENT_DEPTH: usize = 3;

/// The deepest a rollout is under `.codex/sessions` (`YYYY/MM/DD/rollout-*.jsonl`).
const CODEX_DEPTH: usize = 4;

/// The one file of a Grok session that is read: `<working folder>/<session>/updates.jsonl` under
/// `.grok/sessions` (AU-20). The other files beside it are never opened.
const GROK_FILE: &str = "updates.jsonl";

#[derive(Clone, Debug)]
pub(super) struct Found {
    pub path: PathBuf,
    pub source: Source,
    /// The Claude Code or Grok session the file counts in; `None` for Codex, named inside the file.
    pub session: Option<String>,
    /// The working folder that the path of a Grok file names; `None` for the other programs,
    /// whose lines name it. Checked against the exclusions and never sent (AU-20).
    pub cwd: Option<String>,
    pub main: bool,
    pub stamp: Stamp,
    /// The handle of the account profile of the folder it was found in; `None` for the usual
    /// folder (AU-18).
    pub profile: Option<String>,
}

/// When both are as before, the file is not read again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Stamp {
    pub size: u64,
    pub modified: Option<SystemTime>,
}

/// `O_NOFOLLOW` refuses a link swapped in after the walk; `O_NONBLOCK` does not wait on a pipe.
pub(crate) fn open_no_link(path: &Path) -> io::Result<File> {
    #[cfg(unix)]
    use rustix::fs::{Mode, OFlags};
    #[cfg(unix)]
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    #[cfg(unix)]
    let file = File::from(rustix::fs::open(path, flags, Mode::empty())?);
    #[cfg(windows)]
    let file = anima_windows::files::read(path, false)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not a regular file",
        ));
    }
    Ok(file)
}

/// The session files of each folder, at most [`MAX_FILES`] in all.
pub(super) fn find(session_folders: &[SessionFolder]) -> Vec<Found> {
    let mut found = Vec::new();
    for folder in session_folders {
        let before = found.len();
        match folder.source {
            Source::ClaudeCode => {
                for project in folders(&folder.path) {
                    for entry in entries(&project) {
                        claude_entry(&entry, &mut found);
                    }
                }
            }
            Source::Codex => walk(&folder.path, CODEX_DEPTH, &mut |entry| {
                if found.len() < MAX_FILES && named(entry, "rollout-") {
                    found.extend(file(entry, Source::Codex, None, true));
                }
            }),
            Source::Grok => {
                for work in folders(&folder.path) {
                    grok_sessions(&work, &mut found);
                }
            }
        }
        for one in &mut found[before..] {
            one.profile.clone_from(&folder.profile);
        }
    }
    found
}

fn claude_entry(entry: &DirEntry, found: &mut Vec<Found>) {
    let path = entry.path();
    let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
        return;
    };
    let session = Some(stem.to_owned());
    if found.len() >= MAX_FILES {
        return;
    }
    if named(entry, "") {
        found.extend(file(entry, Source::ClaudeCode, session, true));
    } else if is_folder(entry) {
        walk(&path.join("subagents"), SUB_AGENT_DEPTH, &mut |agent| {
            if found.len() < MAX_FILES && named(agent, "agent-") {
                found.extend(file(agent, Source::ClaudeCode, session.clone(), false));
            }
        });
    }
}

/// The `updates.jsonl` of each session folder of the working folder `work`, whose name encodes
/// the working folder; none when the name does not decode.
fn grok_sessions(work: &Path, found: &mut Vec<Found>) {
    let Some(cwd) = work
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(grok_working_folder)
    else {
        return;
    };
    for session in folders(work) {
        let Some(id) = session.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        for entry in entries(&session) {
            let updates = entry.file_name() == GROK_FILE
                && entry.file_type().is_ok_and(|kind| kind.is_file());
            if found.len() < MAX_FILES && updates {
                found.extend(
                    file(&entry, Source::Grok, Some(id.to_owned()), true).map(|file| Found {
                        cwd: Some(cwd.clone()),
                        ..file
                    }),
                );
            }
        }
    }
}

fn file(entry: &DirEntry, source: Source, session: Option<String>, main: bool) -> Option<Found> {
    // `DirEntry::metadata` does not follow a link.
    let metadata = entry.metadata().ok()?;
    Some(Found {
        path: entry.path(),
        source,
        session,
        cwd: None,
        main,
        stamp: Stamp {
            size: metadata.len(),
            modified: metadata.modified().ok(),
        },
        profile: None,
    })
}

fn walk(folder: &Path, depth: usize, visit: &mut dyn FnMut(&DirEntry)) {
    for entry in entries(folder) {
        if is_folder(&entry) {
            if depth > 1 {
                walk(&entry.path(), depth - 1, visit);
            }
        } else {
            visit(&entry);
        }
    }
}

fn folders(folder: &Path) -> Vec<PathBuf> {
    entries(folder)
        .iter()
        .filter(|entry| is_folder(entry))
        .map(DirEntry::path)
        .collect()
}

fn entries(folder: &Path) -> Vec<DirEntry> {
    fs::read_dir(folder)
        .map_or_default(|read| read.filter_map(Result::ok).take(MAX_FILES).collect())
}

fn is_folder(entry: &DirEntry) -> bool {
    entry.file_type().is_ok_and(|kind| kind.is_dir())
}

fn named(entry: &DirEntry, prefix: &str) -> bool {
    let name = entry.file_name();
    let name = name.to_string_lossy();
    entry.file_type().is_ok_and(|kind| kind.is_file())
        && name.starts_with(prefix)
        && name.ends_with(".jsonl")
}
