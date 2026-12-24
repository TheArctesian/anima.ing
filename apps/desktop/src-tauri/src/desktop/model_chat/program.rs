//! Where the program of a provider is on this computer, for an application that no shell started.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Why there is no answer: a fixed code for the page, never the words of a program.
pub(super) type Refusal = &'static str;

/// Where these programs are often installed, for a login shell that gave no `PATH`.
const USUAL: [&str; 6] = [
    ".local/bin",
    ".claude/local",
    ".bun/bin",
    ".npm-global/bin",
    ".volta/bin",
    ".nix-profile/bin",
];

pub(super) struct Program {
    pub file: PathBuf,
    /// A copy from npm is a script that looks for `node` on the `PATH`.
    pub path: OsString,
}

pub(super) async fn find(name: &str) -> Option<Program> {
    let mut folders = crate::command_line::path_folders().await;
    if let Some(home) = std::env::home_dir() {
        folders.extend(USUAL.iter().map(|below| home.join(below)));
    }
    folders.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    folders.retain(|folder| folder.is_absolute());
    let file = folders
        .iter()
        .map(|folder| folder.join(name))
        .find(|file| executable(file))?;
    let path = std::env::join_paths(&folders).ok()?;
    Some(Program { file, path })
}

fn executable(file: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::metadata(file)
        .is_ok_and(|found| found.is_file() && found.permissions().mode() & 0o111 != 0)
}
