//! The install on demand of K12 Section 6 (THR-290, BOT-031, BOT-060 to BOT-063). The recipe comes
//! from the catalogue compiled into the runner; the hub only names the program. The supervisor
//! downloads the script and checks its SHA-256 before anything runs (BOT-062); then the helper
//! `stage` as the install user writes it into the folder of the version, and the script runs as
//! the install user with a clean environment, no input, no kept output and a limit of 10 minutes.
//!
//! The entries of Claude Code and Codex are `BI2a` and `BI2b` of bots.md, which wait for `BI0`, so the
//! catalogue is empty: an install gives `failed` with the cause `no_recipe`. TH217 moves the copy
//! of TH204 in the hub here and deletes it there.

use std::{
    io::{self, Write as _},
    os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _},
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use anima_runner_channel::message::{InstallOutcome, Program};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt as _;

use crate::{children::Children, privilege::Identity};

#[cfg(test)]
mod tests;

/// The largest script that the runner downloads.
pub const LARGEST_SCRIPT: usize = 4 * 1024 * 1024;

/// The longest install (K12 Section 6).
pub const LIMIT: Duration = Duration::from_secs(600);

/// One recipe of the catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub program: Program,
    /// An `https` address of the vendor.
    pub source: &'static str,
    pub sha256: [u8; 32],
    pub version: &'static str,
    /// The fixed arguments of the script; never text of a person or an agent.
    pub arguments: &'static [&'static str],
    /// The program that the install leaves, below the folder of the version.
    pub binary: &'static str,
}

/// The catalogue of the runner (BOT-040, BOT-060): empty until `BI2a` and `BI2b`.
pub const CATALOGUE: &[Recipe] = &[];

/// The recipe of `program` in `catalogue`.
#[must_use]
pub fn recipe(catalogue: &[Recipe], program: Program) -> Option<Recipe> {
    catalogue
        .iter()
        .copied()
        .find(|recipe| recipe.program == program)
}

/// Why an install failed: the fixed causes of K12 Section 6, and `no_recipe` for a program that
/// the catalogue does not name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Cause {
    #[error("checksum")]
    Checksum,
    #[error("download")]
    Download,
    #[error("too_large")]
    TooLarge,
    #[error("timed_out")]
    TimedOut,
    #[error("exit")]
    Exit,
    #[error("no_binary")]
    NoBinary,
    #[error("folder")]
    Folder,
    #[error("disk")]
    Disk,
    #[error("no_recipe")]
    NoRecipe,
}

/// The fixed steps of one install, in the folder of its version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub recipe: Recipe,
    /// `<programs>/<program>/<version>`: also the home of the install.
    pub folder: PathBuf,
    pub binary: PathBuf,
}

fn plain_version(version: &str) -> bool {
    (1..=64).contains(&version.len())
        && !version.starts_with('.')
        && version
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".+-".contains(&byte))
}

fn plain_relative(path: &str) -> bool {
    let path = Path::new(path);
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)))
}

fn fixed_argument(argument: &str) -> bool {
    !argument.chars().any(char::is_control)
        && !argument
            .split_whitespace()
            .any(|word| word == "sudo" || word == "su")
}

/// The plan of `recipe` below `programs`, or `None` for a recipe that breaks BOT-061 or BOT-063.
#[must_use]
pub fn plan(recipe: Recipe, programs: &Path) -> Option<Plan> {
    let sound = recipe.source.starts_with("https://")
        && !recipe.source.contains(char::is_whitespace)
        && plain_version(recipe.version)
        && recipe
            .arguments
            .iter()
            .all(|argument| fixed_argument(argument))
        && plain_relative(recipe.binary);
    let folder = programs.join(recipe.program.as_str()).join(recipe.version);
    sound.then(|| Plan {
        recipe,
        binary: folder.join(recipe.binary),
        folder,
    })
}

/// Checks the script against the checksum of the recipe.
///
/// # Errors
/// [`Cause::Checksum`] on a difference.
pub fn verify(script: &[u8], sha256: &[u8; 32]) -> Result<(), Cause> {
    if Sha256::digest(script).as_slice() == sha256 {
        Ok(())
    } else {
        Err(Cause::Checksum)
    }
}

/// The helper `stage`, as the install user: checks the script of `input` again and writes it,
/// mode `0500`, into the folder of the version, which it makes `0755`.
///
/// # Errors
/// [`Cause::Checksum`] or [`Cause::Folder`].
pub fn stage(folder: &Path, sha256: &[u8; 32], script: &[u8]) -> Result<(), Cause> {
    verify(script, sha256)?;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o755)
        .create(folder)
        .map_err(|_| Cause::Folder)?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o500)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(folder.join(".install.sh"))
        .map_err(|error| {
            if error.raw_os_error() == Some(28) {
                Cause::Disk
            } else {
                Cause::Folder
            }
        })?;
    file.write_all(script).map_err(|_| Cause::Disk)
}

async fn download(http: &reqwest::Client, source: &str) -> Result<Vec<u8>, Cause> {
    let mut response = http
        .get(source)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|_| Cause::Download)?;
    let mut script = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| Cause::Download)? {
        if script.len() + chunk.len() > LARGEST_SCRIPT {
            return Err(Cause::TooLarge);
        }
        script.extend_from_slice(&chunk);
    }
    Ok(script)
}

/// Runs `plan` as `user`: `present` when the program is already there, else download, checksum,
/// stage and script.
///
/// # Errors
/// A [`Cause`]; nothing runs before the checksum matches.
pub async fn install(
    plan: &Plan,
    children: &Children,
    user: Identity,
    http: &reqwest::Client,
) -> Result<InstallOutcome, Cause> {
    if std::fs::symlink_metadata(&plan.binary).is_ok() {
        return Ok(InstallOutcome::Present);
    }
    let script = download(http, plan.recipe.source).await?;
    verify(&script, &plan.recipe.sha256)?;
    let hex = crate::place::hex(&plan.recipe.sha256);
    let mut staging = children.helper(user, "stage");
    staging.arg(&plan.folder).arg(hex).stdin(Stdio::piped());
    let mut child = staging.spawn().map_err(|_| Cause::Folder)?;
    if let Some(mut input) = child.stdin.take() {
        input.write_all(&script).await.map_err(|_| Cause::Folder)?;
    }
    let staged = child.wait().await.map_err(|_| Cause::Folder)?;
    if !staged.success() {
        return Err(Cause::Folder);
    }
    let mut command = children.command(Path::new("/bin/sh"), user);
    command
        .arg(plan.folder.join(".install.sh"))
        .args(plan.recipe.arguments)
        .current_dir(&plan.folder)
        .env("HOME", &plan.folder);
    let mut script = command.spawn().map_err(|_| Cause::Exit)?;
    let status = tokio::time::timeout(LIMIT, script.wait())
        .await
        .map_err(|_| Cause::TimedOut)?
        .map_err(|_| Cause::Exit)?;
    if !status.success() {
        return Err(Cause::Exit);
    }
    if std::fs::symlink_metadata(&plan.binary).is_err() {
        return Err(Cause::NoBinary);
    }
    Ok(InstallOutcome::Installed)
}

/// The SHA-256 that the helper `stage` gets as 64 hex digits.
#[must_use]
pub fn parse_sha256(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 {
        return None;
    }
    let mut bytes = [0_u8; 32];
    for (at, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(hex.get(at * 2..at * 2 + 2)?, 16).ok()?;
    }
    Some(bytes)
}

/// Reads at most [`LARGEST_SCRIPT`] bytes of a script from `input`.
///
/// # Errors
/// [`Cause::TooLarge`] or [`Cause::Folder`].
pub fn read_script(input: &mut impl io::Read) -> Result<Vec<u8>, Cause> {
    use io::Read as _;
    let mut script = Vec::new();
    let limit = u64::try_from(LARGEST_SCRIPT + 1).unwrap_or(u64::MAX);
    input
        .take(limit)
        .read_to_end(&mut script)
        .map_err(|_| Cause::Folder)?;
    if script.len() > LARGEST_SCRIPT {
        Err(Cause::TooLarge)
    } else {
        Ok(script)
    }
}
